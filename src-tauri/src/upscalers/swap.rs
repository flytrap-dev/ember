use super::catalog::Release;
use super::{blob_hash, family_for, format_version};
use crate::config::{explain_io, read_json, write_json};
use crate::winsys::file_version;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::{DirEntry, WalkDir};

const OLDEST_SWAPPABLE_DLSS: u16 = 2;

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct SwapRecord {
    original_version: Option<String>,
    applied: Vec<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct InstalledDll {
    pub path: PathBuf,
    pub relative: String,
    pub file_name: String,
    pub label: String,
    pub vendor: String,
    pub version: Option<String>,
    pub release: Option<String>,
    pub sha: Option<String>,
    pub swapped: bool,
    pub original_version: Option<String>,
}

fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

fn backup_file(path: &Path) -> PathBuf {
    sibling(path, ".ember-original")
}

fn record_file(path: &Path) -> PathBuf {
    sibling(path, ".ember.json")
}

fn hash(path: &Path) -> Result<String, String> {
    blob_hash(path).map_err(|error| explain_io(path, &error))
}

fn active_record(path: &Path) -> Option<SwapRecord> {
    let record: SwapRecord = read_json(&record_file(path))?;
    let is_ours = backup_file(path).is_file() && record.applied.contains(&blob_hash(path).ok()?);
    is_ours.then_some(record)
}

fn is_searchable(entry: &DirEntry) -> bool {
    let name = entry.file_name().to_string_lossy().to_lowercase();
    !(entry.depth() > 0 && entry.file_type().is_dir() && name.contains("backup"))
}

fn describe(path: PathBuf, root: &Path, releases: &[Release]) -> Option<InstalledDll> {
    let family = family_for(&path.file_name()?.to_string_lossy())?;
    let size = fs::metadata(&path).ok()?.len();
    let record = active_record(&path);
    let could_match = releases
        .iter()
        .any(|release| release.size == size && release.file_name() == family.file_name);
    let sha = (could_match || record.is_some()).then(|| blob_hash(&path).ok()).flatten();
    let release = releases
        .iter()
        .find(|release| Some(&release.sha) == sha.as_ref())
        .map(|release| release.tag.trim_start_matches('v').to_string());
    Some(InstalledDll {
        relative: path.strip_prefix(root).unwrap_or(&path).to_string_lossy().into_owned(),
        file_name: family.file_name.into(),
        label: family.label.into(),
        vendor: family.vendor.into(),
        version: file_version(&path).map(format_version),
        swapped: record.is_some(),
        original_version: record.and_then(|record| record.original_version),
        release,
        sha,
        path,
    })
}

pub fn scan(root: &Path, releases: &[Release]) -> Vec<InstalledDll> {
    WalkDir::new(root)
        .into_iter()
        .filter_entry(is_searchable)
        .flatten()
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| family_for(&entry.file_name().to_string_lossy()).is_some())
        .filter_map(|entry| describe(entry.into_path(), root, releases))
        .collect()
}

fn replace(target: &Path, source: &Path, source_sha: &str) -> Result<(), String> {
    let backup = backup_file(target);
    let mut record = match active_record(target) {
        Some(record) => record,
        None => {
            let pending = sibling(target, ".ember-tmp");
            fs::copy(target, &pending)
                .and_then(|_| fs::rename(&pending, &backup))
                .map_err(|error| {
                    let _ = fs::remove_file(&pending);
                    explain_io(target, &error)
                })?;
            SwapRecord {
                original_version: file_version(target).map(format_version),
                applied: Vec::new(),
            }
        }
    };
    if !record.applied.iter().any(|sha| sha == source_sha) {
        record.applied.push(source_sha.to_string());
    }
    write_json(&record_file(target), &record)?;

    let incoming = sibling(target, ".ember-tmp");
    fs::copy(source, &incoming)
        .and_then(|_| fs::rename(&incoming, target))
        .map_err(|error| {
            let _ = fs::remove_file(&incoming);
            explain_io(target, &error)
        })
}

pub fn check_compatible(target: &InstalledDll) -> Result<(), String> {
    let major = target
        .version
        .as_deref()
        .and_then(|version| version.split('.').next())
        .and_then(|major| major.parse::<u16>().ok());
    if target.file_name == "nvngx_dlss.dll" && major.is_some_and(|major| major < OLDEST_SWAPPABLE_DLSS) {
        return Err("This game uses DLSS 1, which cannot be replaced by newer versions".into());
    }
    Ok(())
}

pub fn swap_all(targets: &[InstalledDll], source: &Path, source_sha: &str) -> Result<usize, String> {
    if targets.is_empty() {
        return Err("This game does not ship that DLL".into());
    }
    for target in targets {
        check_compatible(target)?;
    }
    let mut newly_swapped: Vec<&Path> = Vec::new();
    for target in targets {
        if hash(&target.path)? == source_sha {
            continue;
        }
        if let Err(error) = replace(&target.path, source, source_sha) {
            for path in newly_swapped {
                let _ = restore(path);
            }
            return Err(error);
        }
        if !target.swapped {
            newly_swapped.push(&target.path);
        }
    }
    Ok(targets.len())
}

pub fn restore(target: &Path) -> Result<(), String> {
    if active_record(target).is_none() {
        return Err("The game has already replaced this file, so there is nothing to restore".into());
    }
    fs::rename(backup_file(target), target).map_err(|error| explain_io(target, &error))?;
    let _ = fs::remove_file(record_file(target));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture {
        dir: tempfile::TempDir,
    }

    impl Fixture {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            fs::create_dir_all(dir.path().join("game\\bin")).unwrap();
            fs::create_dir_all(dir.path().join("game\\_DLSS5_Backup")).unwrap();
            let fixture = Fixture { dir };
            fs::write(fixture.target(), "original").unwrap();
            fs::write(fixture.root().join("_DLSS5_Backup\\nvngx_dlss.dll"), "ignored").unwrap();
            fixture
        }

        fn root(&self) -> PathBuf {
            self.dir.path().join("game")
        }

        fn target(&self) -> PathBuf {
            self.root().join("bin\\nvngx_dlss.dll")
        }

        fn source(&self, content: &str) -> (PathBuf, String) {
            let file = self.dir.path().join(format!("{content}.dll"));
            fs::write(&file, content).unwrap();
            let sha = blob_hash(&file).unwrap();
            (file, sha)
        }

        fn swap(&self, content: &str) -> Result<usize, String> {
            let (source, sha) = self.source(content);
            swap_all(&scan(&self.root(), &[]), &source, &sha)
        }

        fn content(&self) -> String {
            fs::read_to_string(self.target()).unwrap()
        }
    }

    #[test]
    fn swapping_twice_still_restores_the_original() {
        let fixture = Fixture::new();
        fixture.swap("first").unwrap();
        fixture.swap("second").unwrap();
        assert_eq!(fixture.content(), "second");
        assert!(scan(&fixture.root(), &[])[0].swapped);
        restore(&fixture.target()).unwrap();
        assert_eq!(fixture.content(), "original");
        assert_eq!(fs::read_dir(fixture.root().join("bin")).unwrap().count(), 1);
    }

    #[test]
    fn a_game_update_is_never_overwritten_by_an_old_backup() {
        let fixture = Fixture::new();
        fixture.swap("first").unwrap();
        fs::write(fixture.target(), "patched by the store").unwrap();
        assert!(!scan(&fixture.root(), &[])[0].swapped);
        assert!(restore(&fixture.target()).is_err());
        fixture.swap("second").unwrap();
        restore(&fixture.target()).unwrap();
        assert_eq!(fixture.content(), "patched by the store");
    }

    #[test]
    fn an_interrupted_swap_keeps_the_original_backup() {
        let fixture = Fixture::new();
        fixture.swap("first").unwrap();
        let mut record: SwapRecord = read_json(&record_file(&fixture.target())).unwrap();
        record.applied.push("never-finished".into());
        write_json(&record_file(&fixture.target()), &record).unwrap();
        fixture.swap("third").unwrap();
        restore(&fixture.target()).unwrap();
        assert_eq!(fixture.content(), "original");
    }

    #[test]
    fn a_failure_part_way_rolls_back() {
        let fixture = Fixture::new();
        let locked = fixture.root().join("zlocked");
        fs::create_dir_all(&locked).unwrap();
        fs::write(locked.join("nvngx_dlss.dll"), "original").unwrap();
        let targets = scan(&fixture.root(), &[]);
        assert_eq!(targets.len(), 2);
        let (source, sha) = fixture.source("new");
        let mut ordered = targets.clone();
        ordered.sort_by_key(|dll| dll.relative.clone());
        fs::create_dir(record_file(&ordered[1].path)).unwrap();
        assert!(swap_all(&ordered, &source, &sha).is_err());
        assert_eq!(fixture.content(), "original");
        assert!(!scan(&fixture.root(), &[]).iter().any(|dll| dll.swapped));
    }

    #[test]
    fn dlss_one_is_refused() {
        let fixture = Fixture::new();
        let mut dll = scan(&fixture.root(), &[]).remove(0);
        dll.version = Some("1.0.13.0".into());
        assert!(check_compatible(&dll).is_err());
        dll.version = Some("2.2.1.0".into());
        assert!(check_compatible(&dll).is_ok());
    }
}

use super::blob_hash;
use crate::config::{copy_file, explain_io, read_json, write_atomic, write_json};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const RESHADE: &str = "dxgi.dll";
const PACK: [&str; 3] = ["nvngx_dlssnr.dll", "renodx-dlss5.addon64", RESHADE];
const CONFLICTS: [&str; 6] =
    [PACK[0], PACK[1], PACK[2], "renodx-dlss.addon64", "ReShade.ini", "ReShadePreset.ini"];
const LEFTOVERS: [&str; 3] = ["ReShade.ini", "ReShade.log", "ReShadePreset.ini"];
const SETTINGS: &[u8] = b"[OVERLAY]\r\nTutorialProgress=4\r\n";
const RESHADE_MARKER: &[u8] = b"crosire's ReShade";
const SEARCH_DEPTH: usize = 8;

type Record = BTreeMap<String, String>;

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Installed {
    No,
    Ember,
    Other,
}

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum LastRun {
    Running,
    Failed,
    DlssOff,
    NoDlssCalls,
}

fn record_file(folder: &Path) -> PathBuf {
    folder.join("dlss5.ember.json")
}

fn hash(path: &Path) -> Result<String, String> {
    blob_hash(path).map_err(|error| explain_io(path, &error))
}

fn copy(source: &Path, target: &Path) -> Result<(), String> {
    copy_file(source, target).map_err(|error| explain_io(target, &error))
}

fn delete(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(explain_io(path, &error)),
        _ => Ok(()),
    }
}

fn has_pack(folder: &Path) -> bool {
    PACK.iter().all(|name| folder.join(name).is_file())
}

pub fn pack_ready(pack: &Path) -> bool {
    has_pack(pack)
}

pub fn import(pack: &Path, chosen: &Path) -> Result<(), String> {
    let source = WalkDir::new(chosen)
        .max_depth(SEARCH_DEPTH)
        .into_iter()
        .flatten()
        .filter(|entry| entry.file_type().is_dir())
        .map(|entry| entry.into_path())
        .find(|folder| has_pack(folder))
        .ok_or_else(|| format!("No folder in there holds all three files: {}", PACK.join(", ")))?;
    let reshade = source.join(RESHADE);
    let content = fs::read(&reshade).map_err(|error| explain_io(&reshade, &error))?;
    if !content.windows(RESHADE_MARKER.len()).any(|window| window == RESHADE_MARKER) {
        return Err(format!("The {RESHADE} in that folder is not ReShade"));
    }
    fs::create_dir_all(pack).map_err(|error| explain_io(pack, &error))?;
    PACK.iter().try_for_each(|name| copy(&source.join(name), &pack.join(name)))
}

pub fn installed(folder: &Path) -> Installed {
    if record_file(folder).is_file() {
        Installed::Ember
    } else if has_pack(folder) {
        Installed::Other
    } else {
        Installed::No
    }
}

pub fn conflict(folder: &Path) -> Option<&'static str> {
    CONFLICTS.into_iter().find(|name| folder.join(name).exists())
}

pub fn install(pack: &Path, folder: &Path) -> Result<(), String> {
    if !has_pack(pack) {
        return Err("Choose the DLSS 5 files first".into());
    }
    if installed(folder) != Installed::No {
        return Err("DLSS 5 is already installed in this game".into());
    }
    if let Some(name) = conflict(folder) {
        return Err(format!("This game already has {name} from another mod. Remove that mod first"));
    }
    let record: Record = PACK
        .iter()
        .map(|name| Ok((name.to_string(), hash(&pack.join(name))?)))
        .collect::<Result<_, String>>()?;
    write_json(&record_file(folder), &record)?;
    let result = PACK
        .iter()
        .try_for_each(|name| copy(&pack.join(name), &folder.join(name)))
        .and_then(|_| write_atomic(&folder.join("ReShade.ini"), SETTINGS));
    if result.is_err() {
        let _ = remove(folder);
    }
    result
}

pub fn remove(folder: &Path) -> Result<(), String> {
    let record: Record =
        read_json(&record_file(folder)).ok_or("Ember did not install DLSS 5 in this game")?;
    let present: Vec<PathBuf> =
        PACK.iter().map(|name| folder.join(name)).filter(|path| path.is_file()).collect();
    for path in &present {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if record.get(name.as_ref()) != Some(&hash(path)?) {
            return Err(format!("{name} was changed by something else, so Ember left everything in place"));
        }
    }
    present.iter().try_for_each(|path| delete(path))?;
    LEFTOVERS.iter().try_for_each(|name| delete(&folder.join(name)))?;
    delete(&record_file(folder))
}

fn read_result(log: &str) -> Option<LastRun> {
    let has = |text: &str| log.contains(text);
    if !has("DLSS5 Generic") {
        return None;
    }
    Some(if has("feature 18 evaluation succeeded") {
        LastRun::Running
    } else if has("feature 18 evaluate failed") || has("feature 18 evaluate raised") {
        LastRun::Failed
    } else if has("skipping NR on NGX evaluate") {
        LastRun::DlssOff
    } else {
        LastRun::NoDlssCalls
    })
}

pub fn last_run(folder: &Path) -> Option<LastRun> {
    read_result(&String::from_utf8_lossy(&fs::read(folder.join("ReShade.log")).ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture {
        dir: tempfile::TempDir,
    }

    impl Fixture {
        fn new() -> Self {
            let fixture = Fixture { dir: tempfile::tempdir().unwrap() };
            for folder in ["source\\deep", "game"] {
                fs::create_dir_all(fixture.path(folder)).unwrap();
            }
            for name in PACK {
                fs::write(fixture.path("source\\deep").join(name), format!("{name} crosire's ReShade")).unwrap();
            }
            fs::write(fixture.path("game\\game.exe"), "game").unwrap();
            fixture
        }

        fn path(&self, name: &str) -> PathBuf {
            self.dir.path().join(name)
        }

        fn ready(self) -> Self {
            import(&self.path("pack"), &self.path("source")).unwrap();
            self
        }

        fn game_files(&self) -> usize {
            fs::read_dir(self.path("game")).unwrap().count()
        }
    }

    #[test]
    fn installs_and_removes_without_a_trace() {
        let fixture = Fixture::new().ready();
        let game = fixture.path("game");
        install(&fixture.path("pack"), &game).unwrap();
        assert_eq!(installed(&game), Installed::Ember);
        fs::write(game.join("ReShade.log"), "x").unwrap();
        assert!(install(&fixture.path("pack"), &game).is_err());
        remove(&game).unwrap();
        assert_eq!(fixture.game_files(), 1);
    }

    #[test]
    fn never_touches_other_mods() {
        let fixture = Fixture::new().ready();
        let game = fixture.path("game");
        fs::write(game.join(RESHADE), "another mod").unwrap();
        assert!(install(&fixture.path("pack"), &game).is_err());
        assert!(remove(&game).is_err());
        assert_eq!(fs::read_to_string(game.join(RESHADE)).unwrap(), "another mod");
        assert_eq!(fixture.game_files(), 2);
    }

    #[test]
    fn keeps_an_existing_preset() {
        let fixture = Fixture::new().ready();
        let preset = fixture.path("game\\ReShadePreset.ini");
        fs::write(&preset, "mine").unwrap();
        assert!(install(&fixture.path("pack"), &fixture.path("game")).is_err());
        assert_eq!(fs::read_to_string(&preset).unwrap(), "mine");
    }

    #[test]
    fn keeps_everything_when_a_file_changed() {
        let fixture = Fixture::new().ready();
        let game = fixture.path("game");
        install(&fixture.path("pack"), &game).unwrap();
        fs::write(game.join(RESHADE), "updated").unwrap();
        assert!(remove(&game).is_err());
        assert!(has_pack(&game));
    }

    #[test]
    fn rejects_a_dxgi_that_is_not_reshade() {
        let fixture = Fixture::new();
        fs::write(fixture.path("source\\deep").join(RESHADE), "something else").unwrap();
        assert!(import(&fixture.path("pack"), &fixture.path("source")).is_err());
        assert!(!pack_ready(&fixture.path("pack")));
    }

    #[test]
    fn reads_the_result_from_the_log() {
        let loaded = "DLSS5 Generic: loaded\n";
        let skipped = format!("{loaded}skipping NR on NGX evaluate: feature 11");
        assert_eq!(read_result("plain ReShade"), None);
        assert_eq!(read_result(loaded), Some(LastRun::NoDlssCalls));
        assert_eq!(read_result(&skipped), Some(LastRun::DlssOff));
        assert_eq!(read_result(&format!("{loaded}feature 18 evaluate failed with 0x1")), Some(LastRun::Failed));
        let worked = format!("{skipped}\ninline feature 18 evaluation succeeded (count=1)");
        assert_eq!(read_result(&worked), Some(LastRun::Running));
    }
}

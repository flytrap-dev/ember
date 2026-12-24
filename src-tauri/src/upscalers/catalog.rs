use super::family_for;
use crate::config::{read_json, write_json};
use crate::http;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;

const BUNDLED: &str = include_str!("../../data/catalog.json");
const REPOSITORIES: [&str; 3] =
    ["NVIDIA/DLSS", "GPUOpen-LibrariesAndSDKs/FidelityFX-SDK", "intel/xess"];
const EXCLUDED_PATHS: [&str; 4] = ["arm64", "aarch64", "/dev/", "debug"];
const MIN_DLL_SIZE: u64 = 10_000;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Release {
    pub repo: String,
    pub tag: String,
    pub path: String,
    pub sha: String,
    pub size: u64,
}

impl Release {
    pub fn file_name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }

    pub fn url(&self) -> String {
        format!("https://raw.githubusercontent.com/{}/{}/{}", self.repo, self.tag, self.path)
    }
}

#[derive(Deserialize)]
struct Tag {
    name: String,
}

#[derive(Deserialize)]
struct Tree {
    tree: Vec<TreeEntry>,
}

#[derive(Deserialize)]
struct TreeEntry {
    path: String,
    sha: String,
    #[serde(default)]
    size: u64,
}

pub fn version_key(tag: &str) -> Vec<u32> {
    tag.trim_start_matches('v')
        .split('.')
        .map(|part| part.chars().take_while(char::is_ascii_digit).collect::<String>())
        .map(|digits| digits.parse().unwrap_or(0))
        .collect()
}

fn is_supported(path: &str) -> bool {
    let lower = path.to_lowercase();
    let file_name = path.rsplit('/').next().unwrap_or(path);
    family_for(file_name).is_some() && !EXCLUDED_PATHS.iter().any(|part| lower.contains(part))
}

fn is_hash(sha: &str) -> bool {
    sha.len() == 40 && sha.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

pub fn load(data_dir: &Path) -> Vec<Release> {
    let bundled: Vec<Release> = serde_json::from_str(BUNDLED).unwrap_or_default();
    let extra: Vec<Release> = read_json(&data_dir.join("catalog-extra.json")).unwrap_or_default();
    let mut seen = HashSet::new();
    let mut releases: Vec<Release> = bundled
        .into_iter()
        .chain(extra)
        .filter(|release| is_supported(&release.path) && is_hash(&release.sha))
        .filter(|release| seen.insert(format!("{}{}", release.file_name(), release.sha)))
        .collect();
    releases.sort_by_key(|release| std::cmp::Reverse(version_key(&release.tag)));
    releases
}

fn newer_tags(repo: &str, known: &[Release]) -> Result<Vec<String>, String> {
    let newest = known
        .iter()
        .filter(|release| release.repo == repo)
        .map(|release| version_key(&release.tag))
        .max()
        .unwrap_or_default();
    let tags: Vec<Tag> = http::get_json(&format!("https://api.github.com/repos/{repo}/tags?per_page=50"))?;
    Ok(tags
        .into_iter()
        .map(|tag| tag.name)
        .filter(|name| name.starts_with('v') && version_key(name) > newest)
        .collect())
}

fn releases_in_tag(repo: &str, tag: &str) -> Result<Vec<Release>, String> {
    let url = format!(
        "https://api.github.com/repos/{repo}/git/trees/{}?recursive=1",
        http::encode_component(tag)
    );
    let tree: Tree = http::get_json(&url)?;
    Ok(tree
        .tree
        .into_iter()
        .filter(|entry| entry.size > MIN_DLL_SIZE && is_supported(&entry.path))
        .map(|entry| Release {
            repo: repo.to_string(),
            tag: tag.to_string(),
            path: entry.path,
            sha: entry.sha,
            size: entry.size,
        })
        .collect())
}

pub fn refresh(data_dir: &Path) -> Result<usize, String> {
    let known = load(data_dir);
    let file = data_dir.join("catalog-extra.json");
    let mut extra: Vec<Release> = read_json(&file).unwrap_or_default();
    let before = extra.len();
    for repo in REPOSITORIES {
        for tag in newer_tags(repo, &known)? {
            extra.extend(releases_in_tag(repo, &tag)?);
        }
    }
    if extra.len() > before {
        write_json(&file, &extra)?;
    }
    Ok(extra.len() - before)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_catalog_is_complete_and_sorted() {
        let dir = tempfile::tempdir().unwrap();
        let releases = load(dir.path());
        assert!(releases.len() > 80);
        for release in &releases {
            assert_eq!(release.sha.len(), 40);
            assert!(release.size > MIN_DLL_SIZE);
        }
        let newest = releases.iter().find(|r| r.file_name() == "nvngx_dlss.dll").unwrap();
        assert_eq!(newest.tag, "v310.9.16");
    }

    #[test]
    fn ignores_entries_with_a_path_as_their_hash() {
        let dir = tempfile::tempdir().unwrap();
        let bundled = load(dir.path());
        let bad = Release { sha: "C:\\Some\\App\\foo".into(), ..bundled[0].clone() };
        write_json(&dir.path().join("catalog-extra.json"), &vec![bad]).unwrap();
        assert_eq!(load(dir.path()).len(), bundled.len());
    }

    #[test]
    fn skips_arm_and_development_builds() {
        assert!(is_supported("lib/Windows_x86_64/rel/nvngx_dlss.dll"));
        assert!(!is_supported("lib/Windows_aarch64/rel/nvngx_dlss.dll"));
        assert!(!is_supported("lib/Windows_x86_64/dev/nvngx_dlss.dll"));
        assert!(!is_supported("bin/other.dll"));
    }
}

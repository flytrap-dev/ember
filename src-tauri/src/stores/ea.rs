use super::registry;
use crate::model::{Game, LaunchTarget, Store};
use crate::text::decode;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

struct InstallerData {
    title: Option<String>,
    content_id: Option<String>,
    exe: Option<PathBuf>,
}

fn parse_installer_data(source: &str, install_dir: &Path) -> Option<InstallerData> {
    let document = roxmltree::Document::parse(source.trim_start_matches('\u{feff}')).ok()?;
    let nodes = || document.descendants().filter(|node| node.is_element());
    let text_of = |tag: &str| {
        nodes()
            .find(|node| node.tag_name().name() == tag)
            .and_then(|node| node.text())
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty())
    };
    let english_title = nodes()
        .filter(|node| node.tag_name().name() == "gameTitle")
        .find(|node| node.attribute("locale") == Some("en_US"))
        .and_then(|node| node.text())
        .map(|text| text.trim().to_string());
    let exe = nodes()
        .filter(|node| node.tag_name().name() == "filePath")
        .filter_map(|node| node.text())
        .map(|path| path.rsplit(']').next().unwrap_or(path).trim().trim_start_matches('\\'))
        .map(|relative| install_dir.join(relative))
        .find(|exe| exe.is_file());
    Some(InstallerData {
        title: english_title.or_else(|| text_of("gameTitle")),
        content_id: text_of("contentID"),
        exe,
    })
}

fn candidate_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = ["SOFTWARE\\EA Games", "SOFTWARE\\Origin Games", "SOFTWARE\\EA Sports"]
        .iter()
        .flat_map(|parent| registry::machine_subkeys(parent))
        .filter_map(|(_, key)| registry::path(&key, "Install Dir"))
        .collect();
    dirs.extend(
        registry::uninstall_entries()
            .iter()
            .filter(|(_, key)| {
                registry::text(key, "Publisher").is_some_and(|name| name.contains("Electronic Arts"))
            })
            .filter_map(|(_, key)| registry::path(key, "InstallLocation")),
    );
    for default_root in ["C:\\Program Files\\EA Games", "C:\\Program Files (x86)\\Origin Games"] {
        if let Ok(entries) = fs::read_dir(default_root) {
            dirs.extend(entries.flatten().map(|entry| entry.path()));
        }
    }
    dirs
}

pub fn scan() -> Vec<Game> {
    let mut seen = HashSet::new();
    candidate_dirs()
        .into_iter()
        .filter(|dir| seen.insert(dir.to_string_lossy().trim_end_matches('\\').to_lowercase()))
        .filter_map(|dir| {
            let bytes = fs::read(dir.join("__Installer\\installerdata.xml")).ok()?;
            let data = parse_installer_data(&decode(&bytes).0, &dir)?;
            let folder = dir.file_name()?.to_string_lossy().into_owned();
            let launch = LaunchTarget::Direct { default_args: String::new() };
            let app_id = data.content_id.unwrap_or_else(|| folder.clone());
            let mut game = Game::new(Store::Ea, app_id, data.title.unwrap_or(folder), dir, launch);
            game.exe = data.exe;
            Some(game)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_title_id_and_launcher() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("Game.exe"), b"").unwrap();
        let source = r#"<?xml version="1.0" encoding="utf-8"?><DiPManifest><contentIDs><contentID>1026482</contentID></contentIDs>
            <gameTitles><gameTitle locale="de_DE">Spiel</gameTitle><gameTitle locale="en_US">The Game</gameTitle></gameTitles>
            <runtime><launcher><filePath>[HKEY_LOCAL_MACHINE\SOFTWARE\EA Games\The Game\Install Dir]Game.exe</filePath></launcher></runtime></DiPManifest>"#;
        let data = parse_installer_data(source, dir.path()).unwrap();
        assert_eq!(data.title.as_deref(), Some("The Game"));
        assert_eq!(data.content_id.as_deref(), Some("1026482"));
        assert_eq!(data.exe, Some(dir.path().join("Game.exe")));
    }
}

use crate::model::{Game, LaunchTarget, Store};
use crate::vdf::{self, Vdf};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use winreg::enums::HKEY_CURRENT_USER;
use winreg::RegKey;

const FLAG_UPDATE_REQUIRED: u64 = 2;
const FLAG_INSTALLED: u64 = 4;
const REDISTRIBUTABLES: &str = "228980";

pub fn root() -> Option<PathBuf> {
    let key = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Valve\\Steam")
        .ok()?;
    let path = super::registry::path(&key, "SteamPath")?;
    path.is_dir().then_some(path)
}

fn library_folders(steam: &Path) -> Vec<PathBuf> {
    let source = fs::read_to_string(steam.join("steamapps\\libraryfolders.vdf")).unwrap_or_default();
    let parsed = vdf::parse(&source);
    let mut folders: Vec<PathBuf> = parsed
        .get("libraryfolders")
        .map(Vdf::entries)
        .unwrap_or_default()
        .iter()
        .filter_map(|(_, folder)| folder.text("path").map(PathBuf::from))
        .collect();
    if folders.is_empty() {
        folders.push(steam.to_path_buf());
    }
    folders
}

fn user_files(steam: &Path, relative: &str) -> Vec<PathBuf> {
    let Ok(users) = fs::read_dir(steam.join("userdata")) else {
        return Vec::new();
    };
    users
        .flatten()
        .map(|user| user.path().join(relative))
        .filter(|file| file.is_file())
        .collect()
}

fn playtimes(steam: &Path) -> HashMap<String, u64> {
    let mut totals = HashMap::new();
    for file in user_files(steam, "config\\localconfig.vdf") {
        let bytes = fs::read(file).unwrap_or_default();
        let parsed = vdf::parse(&String::from_utf8_lossy(&bytes));
        let apps = parsed.path(&["UserLocalConfigStore", "Software", "Valve", "Steam", "apps"]);
        for (app_id, app) in apps.map(Vdf::entries).unwrap_or_default() {
            if let Some(minutes) = app.number("Playtime") {
                *totals.entry(app_id.clone()).or_default() += minutes;
            }
        }
    }
    totals
}

pub fn cs2_video_config() -> Option<PathBuf> {
    user_files(&root()?, "730\\local\\cfg\\cs2_video.txt")
        .into_iter()
        .max_by_key(|file| fs::metadata(file).and_then(|data| data.modified()).ok())
}

fn is_tool(app_id: &str, name: &str) -> bool {
    app_id == REDISTRIBUTABLES
        || name.starts_with("Proton ")
        || name.starts_with("Steam Linux Runtime")
        || name == "SteamVR"
}

fn read_manifest(steam: &Path, library: &Path, file: &Path) -> Option<Game> {
    let parsed = vdf::parse(&fs::read_to_string(file).ok()?);
    let state = parsed.get("AppState")?;
    let app_id = state.text("appid")?;
    let name = state.text("name")?;
    let flags = state.number("StateFlags").unwrap_or(0);
    if flags & FLAG_INSTALLED == 0 || is_tool(app_id, name) || app_id.parse::<u32>().is_err() {
        return None;
    }
    let install_dir = library.join("steamapps\\common").join(state.text("installdir")?);
    let launch = LaunchTarget::Command {
        program: steam.join("steam.exe"),
        before_args: format!("-applaunch {app_id}"),
    };
    let mut game = Game::new(Store::Steam, app_id, name, install_dir, launch);
    game.size_bytes = state.number("SizeOnDisk").filter(|size| *size > 0);
    game.last_played = state.number("LastPlayed").filter(|time| *time > 0);
    game.needs_update = flags & FLAG_UPDATE_REQUIRED != 0;
    Some(game)
}

pub fn scan() -> Vec<Game> {
    let Some(steam) = root() else {
        return Vec::new();
    };
    let playtimes = playtimes(&steam);
    let mut games = Vec::new();
    for library in library_folders(&steam) {
        let Ok(entries) = fs::read_dir(library.join("steamapps")) else {
            continue;
        };
        for entry in entries.flatten() {
            let file_name = entry.file_name().to_string_lossy().to_lowercase();
            if !file_name.starts_with("appmanifest_") || !file_name.ends_with(".acf") {
                continue;
            }
            if let Some(mut game) = read_manifest(&steam, &library, &entry.path()) {
                game.playtime_minutes = playtimes.get(&game.app_id).copied();
                games.push(game);
            }
        }
    }
    games
}

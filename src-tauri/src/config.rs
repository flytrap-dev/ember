use crate::model::{Game, LaunchTarget, Store};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[serde(rename_all = "lowercase")]
pub enum LaunchMode {
    #[default]
    Store,
    Direct,
}

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct EnvVar {
    pub name: String,
    pub value: String,
}

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct GameOptions {
    pub args: String,
    pub mode: LaunchMode,
    pub exe: Option<PathBuf>,
    pub env: Vec<EnvVar>,
    pub favorite: bool,
    pub hidden: bool,
    pub last_launched: Option<u64>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ManualGame {
    pub id: String,
    pub name: String,
    pub exe: PathBuf,
    pub install_dir: PathBuf,
}

impl ManualGame {
    pub fn to_game(&self) -> Game {
        let launch = LaunchTarget::Direct { default_args: String::new() };
        let mut game = Game::new(Store::Manual, &self.id, &self.name, &self.install_dir, launch);
        game.exe = Some(self.exe.clone());
        game
    }
}

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub manual_games: Vec<ManualGame>,
    pub options: BTreeMap<String, GameOptions>,
    pub quit_on_close: bool,
}

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".ember-tmp");
    let temporary = PathBuf::from(temporary);
    fs::write(&temporary, bytes)
        .and_then(|_| fs::rename(&temporary, path))
        .map_err(|error| {
            let _ = fs::remove_file(&temporary);
            explain_io(path, &error)
        })
}

pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    write_atomic(path, &serde_json::to_vec_pretty(value).map_err(|error| error.to_string())?)
}

pub fn explain_io(path: &Path, error: &std::io::Error) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    match error.raw_os_error() {
        Some(5) => format!("NEEDS_ADMIN: Windows denied access to {name}"),
        Some(32) | Some(33) => format!("{name} is in use. Close the game and its store client, then try again"),
        Some(112) => format!("Not enough disk space to write {name}"),
        _ => format!("{name}: {error}"),
    }
}

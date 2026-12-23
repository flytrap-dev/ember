use crate::model::Game;
use std::path::{Path, PathBuf};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

fn process_paths() -> Vec<PathBuf> {
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::Always),
    );
    system
        .processes()
        .values()
        .filter_map(|process| process.exe().map(lowercase))
        .collect()
}

fn lowercase(path: &Path) -> PathBuf {
    PathBuf::from(path.to_string_lossy().replace('/', "\\").to_lowercase())
}

pub fn running_ids(games: &[Game]) -> Vec<String> {
    let processes = process_paths();
    games
        .iter()
        .filter(|game| {
            let dir = lowercase(&game.install_dir);
            processes.iter().any(|exe| exe.starts_with(&dir))
        })
        .map(|game| game.id.clone())
        .collect()
}

pub fn ensure_closed(game: &Game) -> Result<(), String> {
    if running_ids(std::slice::from_ref(game)).is_empty() {
        return Ok(());
    }
    Err(format!("{} is running. Close it first", game.name))
}

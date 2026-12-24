use super::inside;
use crate::http::encode_component;
use crate::model::{Game, LaunchTarget, Store};
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Manifest {
    display_name: String,
    install_location: String,
    app_name: String,
    #[serde(default)]
    launch_executable: String,
    #[serde(default)]
    catalog_namespace: String,
    #[serde(default)]
    catalog_item_id: String,
    #[serde(default)]
    main_game_app_name: String,
    #[serde(default)]
    app_categories: Vec<String>,
    #[serde(default)]
    install_size: u64,
}

pub fn data_dir() -> PathBuf {
    let program_data = std::env::var("ProgramData").unwrap_or_else(|_| "C:\\ProgramData".into());
    PathBuf::from(program_data).join("Epic\\EpicGamesLauncher\\Data")
}

fn is_game(manifest: &Manifest) -> bool {
    let is_addon = !manifest.main_game_app_name.is_empty()
        && manifest.main_game_app_name != manifest.app_name;
    !is_addon && manifest.app_categories.iter().any(|category| category == "games")
}

fn to_game(manifest: Manifest) -> Game {
    let app_path = [&manifest.catalog_namespace, &manifest.catalog_item_id, &manifest.app_name]
        .iter()
        .filter(|part| !part.is_empty())
        .map(|part| encode_component(part))
        .collect::<Vec<_>>()
        .join("%3A");
    let uri = format!("com.epicgames.launcher://apps/{app_path}?action=launch&silent=true");
    let install_dir = PathBuf::from(manifest.install_location.replace('/', "\\"));
    let app_id = if manifest.catalog_item_id.is_empty() {
        manifest.app_name
    } else {
        manifest.catalog_item_id
    };
    let exe = inside(&install_dir, &manifest.launch_executable);
    let mut game = Game::new(Store::Epic, app_id, manifest.display_name, install_dir, LaunchTarget::Uri(uri));
    game.exe = exe.filter(|exe| exe.is_file());
    game.size_bytes = Some(manifest.install_size).filter(|size| *size > 0);
    game
}

pub fn scan() -> Vec<Game> {
    let Ok(entries) = fs::read_dir(data_dir().join("Manifests")) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "item"))
        .filter_map(|entry| fs::read_to_string(entry.path()).ok())
        .filter_map(|source| serde_json::from_str::<Manifest>(&source).ok())
        .filter(is_game)
        .map(to_game)
        .collect()
}

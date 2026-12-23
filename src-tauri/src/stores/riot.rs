use crate::model::{Game, LaunchTarget, Store};
use std::fs;
use std::path::{Path, PathBuf};

fn display_name(product: &str) -> Option<&'static str> {
    match product {
        "valorant" => Some("VALORANT"),
        "league_of_legends" => Some("League of Legends"),
        "bacon" => Some("Legends of Runeterra"),
        "lion" => Some("2XKO"),
        _ => None,
    }
}

fn client_path(root: &Path) -> Option<PathBuf> {
    let source = fs::read_to_string(root.join("RiotClientInstalls.json")).ok()?;
    let parsed: serde_json::Value = serde_json::from_str(&source).ok()?;
    let path = PathBuf::from(parsed["rc_default"].as_str()?.replace('/', "\\"));
    path.is_file().then_some(path)
}

fn install_path(settings: &str) -> Option<PathBuf> {
    let line = settings
        .lines()
        .find_map(|line| line.trim().strip_prefix("product_install_full_path:"))?;
    Some(PathBuf::from(line.trim().trim_matches('"').replace('/', "\\")))
}

pub fn scan() -> Vec<Game> {
    let program_data = std::env::var("ProgramData").unwrap_or_else(|_| "C:\\ProgramData".into());
    let root = PathBuf::from(program_data).join("Riot Games");
    let Some(client) = client_path(&root) else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(root.join("Metadata")) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let folder = entry.file_name().to_string_lossy().into_owned();
            let (product, patchline) = folder.split_once('.')?;
            let name = display_name(product).filter(|_| patchline == "live")?;
            let settings = entry.path().join(format!("{folder}.product_settings.yaml"));
            let install_dir = install_path(&fs::read_to_string(settings).ok()?)?;
            let launch = LaunchTarget::Command {
                program: client.clone(),
                before_args: format!("--launch-product={product} --launch-patchline={patchline}"),
            };
            let mut game = Game::new(Store::Riot, product, name, install_dir, launch);
            game.store_accepts_args = false;
            game.icon = Some(entry.path().join(format!("{folder}.ico"))).filter(|icon| icon.is_file());
            Some(game)
        })
        .collect()
}

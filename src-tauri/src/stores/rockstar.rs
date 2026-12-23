use super::registry;
use crate::model::{Game, LaunchTarget, Store};

const NOT_GAMES: [&str; 3] = ["Launcher", "Rockstar Games Social Club", "Steam"];

pub fn scan() -> Vec<Game> {
    registry::machine_subkeys("SOFTWARE\\Rockstar Games")
        .into_iter()
        .filter(|(name, _)| !NOT_GAMES.contains(&name.as_str()))
        .filter_map(|(name, key)| {
            let install_dir = registry::path(&key, "InstallFolder")?;
            let launch = LaunchTarget::Direct { default_args: String::new() };
            Some(Game::new(Store::Rockstar, name.clone(), name, install_dir, launch))
        })
        .collect()
}

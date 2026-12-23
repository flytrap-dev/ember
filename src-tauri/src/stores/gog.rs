use super::registry;
use crate::model::{Game, LaunchTarget, Store};

pub fn scan() -> Vec<Game> {
    registry::machine_subkeys("SOFTWARE\\GOG.com\\Games")
        .into_iter()
        .filter(|(_, key)| registry::text(key, "dependsOn").is_none())
        .filter_map(|(id, key)| {
            let launch = LaunchTarget::Direct {
                default_args: registry::text(&key, "launchParam").unwrap_or_default(),
            };
            let name = registry::text(&key, "gameName")?;
            let mut game = Game::new(Store::Gog, id, name, registry::path(&key, "path")?, launch);
            game.exe = registry::path(&key, "exe").filter(|exe| exe.is_file());
            Some(game)
        })
        .collect()
}

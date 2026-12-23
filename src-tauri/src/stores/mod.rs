mod battlenet;
mod ea;
mod epic;
mod gog;
mod registry;
mod riot;
mod rockstar;
pub mod steam;
mod ubisoft;
mod xbox;

pub use epic::data_dir as epic_data_dir;

use crate::inspect;
use crate::model::Game;
use std::collections::HashSet;

fn install_key(game: &Game) -> String {
    game.install_dir
        .to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

pub fn scan_all(manual: Vec<Game>) -> Vec<Game> {
    let scanners: [fn() -> Vec<Game>; 9] = [
        steam::scan,
        epic::scan,
        gog::scan,
        ubisoft::scan,
        xbox::scan,
        riot::scan,
        battlenet::scan,
        rockstar::scan,
        ea::scan,
    ];
    let found: Vec<Vec<Game>> = std::thread::scope(|scope| {
        let workers: Vec<_> = scanners.iter().map(|scan| scope.spawn(scan)).collect();
        workers
            .into_iter()
            .map(|worker| worker.join().unwrap_or_default())
            .collect()
    });

    let mut seen_dirs = HashSet::new();
    let mut seen_ids = HashSet::new();
    let mut games: Vec<Game> = found
        .into_iter()
        .flatten()
        .chain(manual)
        .filter(|game| game.install_dir.is_dir())
        .filter(|game| seen_ids.insert(game.id.clone()) && seen_dirs.insert(install_key(game)))
        .collect();

    std::thread::scope(|scope| {
        for game in games.iter_mut() {
            scope.spawn(|| inspect::fill_details(game));
        }
    });
    games.sort_by_key(|game| game.name.to_lowercase());
    games
}

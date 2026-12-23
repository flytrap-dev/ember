use crate::model::{Engine, Game, Store};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const NOT_THE_GAME: [&str; 24] = [
    "crash", "unins", "setup", "redist", "report", "anticheat", "battleye", "beservice", "vc_",
    "dxsetup", "cefprocess", "subprocess", "helper", "touchup", "cleanup", "installer", "webhelper",
    "protected", "diagnostic", "benchmark", "vconsole",
    "unittest", "editor", "dedicated",
];

struct Candidate {
    path: PathBuf,
    size: u64,
    depth: usize,
}

pub fn normalize(name: &str) -> String {
    name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn acronym(name: &str) -> String {
    name.split(|c: char| !c.is_alphanumeric())
        .filter_map(|word| word.chars().next())
        .flat_map(char::to_lowercase)
        .collect()
}

fn score(candidate: &Candidate, game_name: &str) -> i64 {
    let stem = candidate.path.file_stem().unwrap_or_default().to_string_lossy().to_lowercase();
    let compact = normalize(stem.trim_end_matches("64").trim_end_matches("32"));
    let game = normalize(game_name);
    let mut score = (candidate.size / 1_000_000).min(150) as i64 - candidate.depth as i64 * 4;
    if NOT_THE_GAME.iter().any(|word| stem.contains(word)) {
        score -= 1000;
    }
    if stem.contains("launcher") {
        score -= 60;
    }
    if stem.ends_with("-shipping") {
        score += 80;
    }
    if compact.len() > 1 && compact == acronym(game_name) {
        score += 200;
    }
    if !compact.is_empty() && (game.contains(&compact) || compact.contains(&game)) {
        score += 100;
    }
    score
}

fn best_exe(candidates: &[Candidate], game_name: &str) -> Option<PathBuf> {
    candidates
        .iter()
        .max_by_key(|candidate| score(candidate, game_name))
        .filter(|candidate| score(candidate, game_name) > -500)
        .map(|candidate| candidate.path.clone())
}

fn renderer(from_store: Option<&Path>, best: Option<&Path>) -> Option<PathBuf> {
    let is_shipping = |path: &&Path| path.to_string_lossy().to_lowercase().ends_with("-shipping.exe");
    best.filter(is_shipping).or(from_store).or(best).map(Path::to_path_buf)
}

fn known_anti_cheat(game: &Game) -> Option<&'static str> {
    match (game.store, game.app_id.as_str()) {
        (Store::Riot, _) => Some("Riot Vanguard"),
        (Store::Steam, "730" | "440" | "570" | "221100" | "4000") => Some("VAC"),
        _ if game.name.contains("Call of Duty") => Some("Ricochet"),
        _ if game.name.starts_with("Fortnite") => Some("Easy Anti-Cheat"),
        _ => None,
    }
}

fn anti_cheat_marker(file_name: &str) -> Option<&'static str> {
    let name = file_name.to_lowercase();
    if name.starts_with("easyanticheat") || name == "start_protected_game.exe" {
        return Some("Easy Anti-Cheat");
    }
    if name == "battleye" || name.starts_with("beservice") {
        return Some("BattlEye");
    }
    if name.starts_with("eaanticheat") {
        return Some("EA AntiCheat");
    }
    if name == "gameguard" {
        return Some("nProtect GameGuard");
    }
    None
}

pub fn unreal_project(install_dir: &Path) -> Option<String> {
    std::fs::read_dir(install_dir).ok()?.flatten().find_map(|entry| {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_project = name != "Engine" && path.join("Content\\Paks").is_dir();
        is_project.then_some(name)
    })
}

fn detect_engine(install_dir: &Path) -> Engine {
    if unreal_project(install_dir).is_some() {
        return Engine::Unreal;
    }
    if install_dir.join("game\\bin\\win64\\engine2.dll").is_file() {
        return Engine::Source2;
    }
    if install_dir.join("UnityPlayer.dll").is_file() {
        return Engine::Unity;
    }
    Engine::Other
}

pub fn fill_details(game: &mut Game) {
    let mut candidates = Vec::new();
    let mut anti_cheats: Vec<&'static str> = known_anti_cheat(game).into_iter().collect();
    for entry in WalkDir::new(&game.install_dir).max_depth(5).into_iter().flatten() {
        let file_name = entry.file_name().to_string_lossy();
        if let Some(found) = anti_cheat_marker(&file_name) {
            if !anti_cheats.contains(&found) {
                anti_cheats.push(found);
            }
        }
        if entry.file_type().is_file() && file_name.to_lowercase().ends_with(".exe") {
            candidates.push(Candidate {
                size: entry.metadata().map(|data| data.len()).unwrap_or(0),
                depth: entry.depth(),
                path: entry.into_path(),
            });
        }
    }
    game.anti_cheat = (!anti_cheats.is_empty()).then(|| anti_cheats.join(" + "));
    game.engine = detect_engine(&game.install_dir);
    let best = best_exe(&candidates, &game.name);
    game.renderer = renderer(game.exe.as_deref(), best.as_deref());
    game.exe = game.exe.take().or(best);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(path: &str, megabytes: u64, depth: usize) -> Candidate {
        Candidate { path: path.into(), size: megabytes * 1_000_000, depth }
    }

    #[test]
    fn picks_the_shipping_exe_over_helpers() {
        let list = [
            candidate("CrashReportClient.exe", 20, 4),
            candidate("squad_launcher.exe", 1, 1),
            candidate("SquadGame-Win64-Shipping.exe", 140, 4),
            candidate("EasyAntiCheat_EOS_Setup.exe", 1, 2),
        ];
        assert_eq!(best_exe(&list, "Squad"), Some("SquadGame-Win64-Shipping.exe".into()));
    }

    #[test]
    fn the_renderer_is_not_the_store_bootstrapper() {
        let [stub, shipping, other] = ["Boot.exe", "Fortnite-Win64-Shipping.exe", "other.exe"].map(Path::new);
        assert_eq!(renderer(Some(stub), Some(shipping)).as_deref(), Some(shipping));
        assert_eq!(renderer(Some(stub), Some(other)).as_deref(), Some(stub));
        assert_eq!(renderer(None, Some(other)).as_deref(), Some(other));
    }

    #[test]
    fn matches_acronyms_and_bitness_suffixes() {
        let cs2 = [candidate("cs2.exe", 3, 4), candidate("helper_tool.exe", 90, 4)];
        assert_eq!(best_exe(&cs2, "Counter-Strike 2"), Some("cs2.exe".into()));
        let wallpaper = [candidate("wallpaper64.exe", 5, 1), candidate("ui32.exe", 30, 3)];
        assert_eq!(best_exe(&wallpaper, "Wallpaper Engine"), Some("wallpaper64.exe".into()));
    }

    #[test]
    fn returns_nothing_when_only_helpers_exist() {
        assert_eq!(best_exe(&[candidate("UnityCrashHandler64.exe", 1, 1)], "X"), None);
    }
}

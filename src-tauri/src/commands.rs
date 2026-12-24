use crate::art::{self, Art};
use crate::config::{read_json, write_json, Config, GameOptions, ManualGame};
use crate::model::Game;
use crate::quality::{self, QualityReport};
use crate::upscalers::library::{Library, LibraryEntry};
use crate::upscalers::models::{self, ModelChoice};
use crate::upscalers::neural::{self, Installed, LastRun};
use crate::upscalers::swap::{self, InstalledDll};
use crate::upscalers::catalog;
use crate::winsys::shell_open;
use crate::{launch, running, stores};
use serde::Serialize;
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, State};

type Reply<T> = Result<T, String>;

pub struct AppState {
    pub art_dir: PathBuf,
    data_dir: PathBuf,
    config: Mutex<Config>,
    games: Mutex<Vec<Game>>,
    file_changes: Mutex<()>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl AppState {
    pub fn new(app: &AppHandle) -> Result<Self, Box<dyn std::error::Error>> {
        let data_dir = app.path().app_local_data_dir()?;
        let art_dir = data_dir.join("art");
        fs::create_dir_all(&art_dir)?;
        let config = read_json(&data_dir.join("config.json")).unwrap_or_default();
        Ok(AppState {
            art_dir,
            data_dir,
            config: Mutex::new(config),
            games: Mutex::default(),
            file_changes: Mutex::default(),
        })
    }

    pub fn quits_on_close(&self) -> bool {
        lock(&self.config).quit_on_close
    }

    fn game(&self, id: &str) -> Reply<Game> {
        lock(&self.games)
            .iter()
            .find(|game| game.id == id)
            .cloned()
            .ok_or_else(|| "That game is no longer installed".into())
    }

    fn update_config<T>(&self, change: impl FnOnce(&mut Config) -> T) -> Reply<T> {
        let mut config = lock(&self.config);
        let mut updated = config.clone();
        let result = change(&mut updated);
        write_json(&self.data_dir.join("config.json"), &updated)?;
        *config = updated;
        Ok(result)
    }

    fn library(&self) -> Library {
        Library::new(&self.data_dir)
    }

    fn dlls(&self, game: &Game) -> Vec<InstalledDll> {
        swap::scan(&game.install_dir, &catalog::load(&self.data_dir))
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameDlls {
    game_id: String,
    dlls: Vec<InstalledDll>,
}

#[derive(Serialize, Clone)]
struct DownloadProgress {
    sha: String,
    received: u64,
    total: u64,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|time| time.as_secs()).unwrap_or(0)
}

#[tauri::command(async)]
pub fn list_games(state: State<AppState>) -> Vec<Game> {
    let manual = lock(&state.config).manual_games.iter().map(ManualGame::to_game).collect();
    let games = stores::scan_all(manual);
    *lock(&state.games) = games.clone();
    games
}

#[tauri::command]
pub fn quit_on_close(state: State<AppState>) -> bool {
    state.quits_on_close()
}

#[tauri::command(async)]
pub fn set_quit_on_close(state: State<AppState>, quit: bool) -> Reply<()> {
    state.update_config(|config| config.quit_on_close = quit)
}

#[tauri::command]
pub fn all_options(state: State<AppState>) -> BTreeMap<String, GameOptions> {
    lock(&state.config).options.clone()
}

#[tauri::command(async)]
pub fn save_options(state: State<AppState>, id: String, options: GameOptions) -> Reply<()> {
    state.update_config(|config| {
        config.options.insert(id, options);
    })
}

fn install_root(exe: &Path) -> Option<PathBuf> {
    let folder = exe.parent()?;
    let lowered = folder.to_string_lossy().to_lowercase();
    let unreal_layout = lowered.ends_with("\\binaries\\win64");
    let root = if unreal_layout { folder.ancestors().nth(3)? } else { folder };
    root.parent().is_some().then(|| root.to_path_buf())
}

#[tauri::command(async)]
pub fn add_manual_game(state: State<AppState>, exe: PathBuf, name: String) -> Reply<String> {
    let name = name.trim().to_string();
    let is_exe = exe.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("exe"));
    if name.is_empty() || !is_exe || !exe.is_file() {
        return Err("Choose a game executable and give it a name".into());
    }
    let install_dir = install_root(&exe).ok_or("Move the game into its own folder first")?;
    state.update_config(|config| {
        let taken = |id: &str| config.manual_games.iter().any(|game| game.id == id);
        let id = (now()..).map(|number| number.to_string()).find(|id| !taken(id)).unwrap_or_default();
        config.manual_games.push(ManualGame { id: id.clone(), name, exe, install_dir });
        format!("manual:{id}")
    })
}

#[tauri::command(async)]
pub fn remove_manual_game(state: State<AppState>, id: String) -> Reply<()> {
    let raw_id = id.strip_prefix("manual:").ok_or("Only games you added can be removed")?;
    state.update_config(|config| {
        config.manual_games.retain(|game| game.id != raw_id);
        config.options.remove(&id);
    })
}

#[tauri::command(async)]
pub fn launch_game(state: State<AppState>, id: String) -> Reply<u64> {
    let game = state.game(&id)?;
    let options = lock(&state.config).options.get(&id).cloned().unwrap_or_default();
    launch::launch(&game, &options)?;
    let launched_at = now();
    state.update_config(|config| {
        config.options.entry(id).or_default().last_launched = Some(launched_at);
    })?;
    Ok(launched_at)
}

#[tauri::command(async)]
pub fn open_folder(state: State<AppState>, id: String) -> Reply<()> {
    shell_open("open", state.game(&id)?.install_dir.as_os_str(), "", None)
}

#[tauri::command(async)]
pub fn running_games(state: State<AppState>) -> Vec<String> {
    let games = lock(&state.games).clone();
    running::running_ids(&games)
}

#[tauri::command(async)]
pub fn game_art(state: State<AppState>, id: String) -> Reply<Art> {
    art::resolve(&state.game(&id)?, &state.art_dir)
}

#[tauri::command(async)]
pub fn set_custom_art(state: State<AppState>, id: String, kind: String, source: PathBuf) -> Reply<()> {
    art::set_custom(&state.art_dir, &state.game(&id)?.id, &kind, &source)
}

#[tauri::command(async)]
pub fn clear_custom_art(state: State<AppState>, id: String, kind: String) -> Reply<()> {
    art::clear_custom(&state.art_dir, &state.game(&id)?.id, &kind)
}

#[tauri::command(async)]
pub fn quality_report(state: State<AppState>, id: String) -> Reply<QualityReport> {
    quality::report(&state.game(&id)?)
}

#[tauri::command(async)]
pub fn apply_quality(
    state: State<AppState>,
    id: String,
    values: BTreeMap<String, String>,
) -> Reply<QualityReport> {
    let game = state.game(&id)?;
    let _guard = lock(&state.file_changes);
    running::ensure_closed(&game)?;
    quality::apply(&game, &values)?;
    quality::report(&game)
}

#[tauri::command(async)]
pub fn restore_quality(state: State<AppState>, id: String) -> Reply<QualityReport> {
    let game = state.game(&id)?;
    let _guard = lock(&state.file_changes);
    running::ensure_closed(&game)?;
    quality::restore(&game)?;
    quality::report(&game)
}

#[tauri::command(async)]
pub fn scan_dlls(state: State<AppState>, id: String) -> Reply<Vec<InstalledDll>> {
    Ok(state.dlls(&state.game(&id)?))
}

#[tauri::command(async)]
pub fn scan_all_dlls(state: State<AppState>) -> Vec<GameDlls> {
    let games = lock(&state.games).clone();
    let releases = catalog::load(&state.data_dir);
    std::thread::scope(|scope| {
        let workers: Vec<_> = games
            .iter()
            .map(|game| {
                let releases = &releases;
                scope.spawn(move || GameDlls {
                    game_id: game.id.clone(),
                    dlls: swap::scan(&game.install_dir, releases),
                })
            })
            .collect();
        workers.into_iter().filter_map(|worker| worker.join().ok()).collect()
    })
}

#[tauri::command(async)]
pub fn dll_library(state: State<AppState>) -> Vec<LibraryEntry> {
    state.library().entries()
}

#[tauri::command(async)]
pub fn refresh_catalog(state: State<AppState>) -> Reply<usize> {
    catalog::refresh(&state.data_dir)
}

#[tauri::command(async)]
pub fn download_dll(app: AppHandle, state: State<AppState>, sha: String) -> Reply<()> {
    let last_percent = std::cell::Cell::new(u64::MAX);
    state.library().download(&sha, |received, total| {
        let percent = received * 100 / total.max(1);
        if last_percent.replace(percent) != percent {
            let progress = DownloadProgress { sha: sha.clone(), received, total };
            let _ = app.emit("download-progress", progress);
        }
    })
}

#[tauri::command(async)]
pub fn import_dll(state: State<AppState>, source: PathBuf) -> Reply<String> {
    state.library().import(&source)
}

#[tauri::command(async)]
pub fn remove_dll(state: State<AppState>, sha: String) -> Reply<()> {
    state.library().remove(&sha)
}

#[tauri::command(async)]
pub fn swap_dll(
    state: State<AppState>,
    id: String,
    file_name: String,
    sha: String,
    accept_anti_cheat_risk: bool,
) -> Reply<Vec<InstalledDll>> {
    let game = state.game(&id)?;
    if let (Some(anti_cheat), false) = (&game.anti_cheat, accept_anti_cheat_risk) {
        return Err(format!("{} uses {anti_cheat}. Confirm the risk first", game.name));
    }
    let _guard = lock(&state.file_changes);
    running::ensure_closed(&game)?;
    let source = state.library().verified_file(&sha, &file_name)?;
    let targets: Vec<InstalledDll> =
        state.dlls(&game).into_iter().filter(|dll| dll.file_name == file_name).collect();
    swap::swap_all(&targets, &source, &sha)?;
    Ok(state.dlls(&game))
}

#[tauri::command(async)]
pub fn restore_dll(state: State<AppState>, id: String, file_name: String) -> Reply<Vec<InstalledDll>> {
    let game = state.game(&id)?;
    let _guard = lock(&state.file_changes);
    running::ensure_closed(&game)?;
    for dll in state.dlls(&game).iter().filter(|dll| dll.swapped && dll.file_name == file_name) {
        swap::restore(&dll.path)?;
    }
    Ok(state.dlls(&game))
}

fn model_exe(state: &AppState, game: &Game) -> Reply<PathBuf> {
    let chosen = lock(&state.config).options.get(&game.id).and_then(|options| options.exe.clone());
    chosen
        .or_else(|| game.renderer.clone())
        .ok_or_else(|| "No executable was found. Choose one in launch options".into())
}

#[derive(Serialize)]
pub struct GameModels {
    exe: PathBuf,
    choices: Vec<ModelChoice>,
}

#[tauri::command(async)]
pub fn game_models(state: State<AppState>, id: String) -> Reply<GameModels> {
    let exe = model_exe(&state, &state.game(&id)?)?;
    let choices = models::read(&exe)?;
    Ok(GameModels { exe, choices })
}

#[tauri::command(async)]
pub fn choose_model(
    state: State<AppState>,
    id: String,
    file_name: String,
    preset: Option<u32>,
) -> Reply<GameModels> {
    let game = state.game(&id)?;
    let exe = model_exe(&state, &game)?;
    let _guard = lock(&state.file_changes);
    models::choose(&exe, &game.name, &file_name, preset)?;
    let choices = models::read(&exe)?;
    Ok(GameModels { exe, choices })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NeuralStatus {
    pack_ready: bool,
    installed: Installed,
    blocked: Option<String>,
    last_run: Option<LastRun>,
}

impl AppState {
    fn neural_pack(&self) -> PathBuf {
        self.data_dir.join("dlss5")
    }

    fn neural_folder(&self, game: &Game) -> Reply<PathBuf> {
        let exe = model_exe(self, game)?;
        exe.parent().map(Path::to_path_buf).ok_or_else(|| "The game folder was not found".into())
    }

    fn neural_block(&self, game: &Game, folder: &Path) -> Option<String> {
        if let Some(anti_cheat) = &game.anti_cheat {
            return Some(format!("Not available, because {anti_cheat} can ban you for these files"));
        }
        let ships_dlss = |dll: &InstalledDll| ["nvngx_dlss.dll", "nvngx_dlssd.dll"].contains(&dll.file_name.as_str());
        if !self.dlls(game).iter().any(ships_dlss) {
            return Some("Not available, because this game has no DLSS".into());
        }
        neural::conflict(folder).map(|name| format!("Another mod already uses {name}. Remove that mod first"))
    }

    fn neural_status(&self, game: &Game) -> Reply<NeuralStatus> {
        let folder = self.neural_folder(game)?;
        let installed = neural::installed(&folder);
        Ok(NeuralStatus {
            pack_ready: neural::pack_ready(&self.neural_pack()),
            blocked: (installed == Installed::No).then(|| self.neural_block(game, &folder)).flatten(),
            last_run: neural::last_run(&folder),
            installed,
        })
    }
}

#[tauri::command(async)]
pub fn neural_status(state: State<AppState>, id: String) -> Reply<NeuralStatus> {
    state.neural_status(&state.game(&id)?)
}

#[tauri::command(async)]
pub fn import_neural(state: State<AppState>, id: String, source: PathBuf) -> Reply<NeuralStatus> {
    let game = state.game(&id)?;
    let _guard = lock(&state.file_changes);
    neural::import(&state.neural_pack(), &source)?;
    state.neural_status(&game)
}

#[tauri::command(async)]
pub fn install_neural(state: State<AppState>, id: String) -> Reply<NeuralStatus> {
    let game = state.game(&id)?;
    let _guard = lock(&state.file_changes);
    running::ensure_closed(&game)?;
    let folder = state.neural_folder(&game)?;
    if let Some(reason) = state.neural_block(&game, &folder) {
        return Err(reason);
    }
    neural::install(&state.neural_pack(), &folder)?;
    state.neural_status(&game)
}

#[tauri::command(async)]
pub fn remove_neural(state: State<AppState>, id: String) -> Reply<NeuralStatus> {
    let game = state.game(&id)?;
    let _guard = lock(&state.file_changes);
    running::ensure_closed(&game)?;
    neural::remove(&state.neural_folder(&game)?)?;
    state.neural_status(&game)
}

#[tauri::command(async)]
pub fn restart_as_admin(app: AppHandle) -> Reply<()> {
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    tauri_plugin_single_instance::destroy(&app);
    shell_open("runas", OsStr::new(&exe), "", None)?;
    app.exit(0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::LaunchTarget;

    fn describe_launch(game: &Game) -> String {
        match &game.launch {
            LaunchTarget::Command { program, before_args } => format!("{} {before_args}", program.display()),
            LaunchTarget::Uri(uri) => uri.clone(),
            LaunchTarget::Direct { .. } => format!("direct {:?}", game.exe),
        }
    }

    #[test]
    fn manual_unreal_games_use_the_top_folder() {
        let exe = Path::new("C:\\Games\\X\\Proj\\Binaries\\Win64\\X-Shipping.exe");
        assert_eq!(install_root(exe), Some(PathBuf::from("C:\\Games\\X")));
        assert_eq!(install_root(Path::new("C:\\Games\\Y\\y.exe")), Some(PathBuf::from("C:\\Games\\Y")));
        assert_eq!(install_root(Path::new("C:\\y.exe")), None);
    }

    #[test]
    #[ignore = "reads the games installed on this PC"]
    fn print_installed_games() {
        let dir = tempfile::tempdir().unwrap();
        let releases = catalog::load(dir.path());
        for game in stores::scan_all(Vec::new()) {
            println!("{} | {} | {:?} | {:?} | {:?} min", game.id, game.name, game.engine, game.anti_cheat, game.playtime_minutes);
            println!("    launch {}", describe_launch(&game));
            println!("    exe {:?} renderer {:?}", game.exe, game.renderer);
            let report = serde_json::to_value(quality::report(&game).unwrap()).unwrap();
            println!("    quality supported={} path={} reason={}", report["supported"], report["path"], report["reason"]);
            for dll in swap::scan(&game.install_dir, &releases) {
                println!("    {} {:?} sdk={:?}", dll.file_name, dll.version, dll.release);
            }
        }
    }
}

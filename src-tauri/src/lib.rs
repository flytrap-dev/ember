mod art;
mod commands;
mod config;
mod http;
mod inspect;
mod launch;
mod model;
mod quality;
mod running;
mod stores;
mod text;
mod tray;
mod upscalers;
mod vdf;
mod winsys;

use std::error::Error;
use tauri::{AppHandle, Manager};

fn prepare(app: &AppHandle) -> Result<(), Box<dyn Error>> {
    let state = commands::AppState::new(app)?;
    let scope = app.asset_protocol_scope();
    scope.allow_directory(&state.art_dir, true)?;
    if let Some(steam) = stores::steam::root() {
        scope.allow_directory(steam.join("appcache\\librarycache"), true)?;
    }
    app.manage(state);
    app.manage(tray::UpdateRequest::default());
    tray::create_window(app)?;
    tray::build(app)?;
    tray::open_with(app, &std::env::args().collect::<Vec<_>>());
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            tray::open_with(app, &args);
        }))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            if let Err(error) = prepare(app.handle()) {
                winsys::show_error(&format!(
                    "Ember couldn't open. Close any other copy of Ember, then try again. If it keeps happening, restart Windows.\n\n{error}"
                ));
                std::process::exit(1);
            }
            Ok(())
        })
        .on_window_event(tray::on_window_event)
        .invoke_handler(tauri::generate_handler![
            tray::take_update_request,
            commands::quit_on_close,
            commands::set_quit_on_close,
            commands::list_games,
            commands::all_options,
            commands::save_options,
            commands::add_manual_game,
            commands::remove_manual_game,
            commands::launch_game,
            commands::open_folder,
            commands::running_games,
            commands::game_art,
            commands::set_custom_art,
            commands::clear_custom_art,
            commands::quality_report,
            commands::apply_quality,
            commands::restore_quality,
            commands::scan_dlls,
            commands::scan_all_dlls,
            commands::dll_library,
            commands::refresh_catalog,
            commands::download_dll,
            commands::import_dll,
            commands::remove_dll,
            commands::swap_dll,
            commands::restore_dll,
            commands::game_models,
            commands::choose_model,
            commands::neural_status,
            commands::import_neural,
            commands::install_neural,
            commands::remove_neural,
            commands::restart_as_admin,
        ])
        .run(tauri::generate_context!())
        .expect("Ember failed to start");
}

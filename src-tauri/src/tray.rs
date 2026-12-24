use crate::commands::AppState;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindowBuilder, Window, WindowEvent};

const START_HIDDEN: &str = "--tray";
const CHECK_UPDATES: &str = "--check-updates";
const WINDOW_WAIT: Duration = Duration::from_secs(15);
const WINDOW_RETRY: Duration = Duration::from_millis(250);

#[derive(Default)]
pub struct UpdateRequest(AtomicBool);

#[tauri::command]
pub fn take_update_request(request: State<UpdateRequest>) -> bool {
    request.0.swap(false, Ordering::SeqCst)
}

pub fn create_window(app: &AppHandle) -> tauri::Result<()> {
    let config = app.config().app.windows[0].clone();
    let deadline = Instant::now() + WINDOW_WAIT;
    loop {
        match WebviewWindowBuilder::from_config(app, &config)?.build() {
            Ok(_) => return Ok(()),
            Err(error) if Instant::now() > deadline => return Err(error),
            Err(_) => std::thread::sleep(WINDOW_RETRY),
        }
    }
}

fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn check_updates(app: &AppHandle) {
    show(app);
    app.state::<UpdateRequest>().0.store(true, Ordering::SeqCst);
    let _ = app.emit("check-updates", ());
}

pub fn open_with(app: &AppHandle, args: &[String]) {
    let has = |flag: &str| args.iter().any(|arg| arg == flag);
    if has(CHECK_UPDATES) {
        check_updates(app);
    } else if !has(START_HIDDEN) {
        show(app);
    }
}

pub fn build(app: &AppHandle) -> tauri::Result<()> {
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "open", "Open Ember", true, None::<&str>)?,
            &MenuItem::with_id(app, "updates", "Check for updates", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", "Quit Ember", true, None::<&str>)?,
        ],
    )?;
    let mut tray = TrayIconBuilder::with_id("ember")
        .tooltip("Ember")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show(app),
            "updates" => check_updates(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

pub fn on_window_event(window: &Window, event: &WindowEvent) {
    if let WindowEvent::CloseRequested { api, .. } = event {
        if !window.state::<AppState>().quits_on_close() {
            api.prevent_close();
            let _ = window.hide();
        }
    }
}

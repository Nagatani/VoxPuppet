mod avatars;
mod server;
mod state;

use avatars::{export_template, AvatarCatalog};
use notify::{Event, RecursiveMode, Watcher};
use serde::Serialize;
use state::{AvatarState, SharedState};
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const DEFAULT_SERVER_PORT: u16 = 14200;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ServerInfo {
    port: u16,
    base_url: String,
    overlay_url: String,
    ws_url: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct OverlayStatus {
    open: bool,
    click_through: bool,
}

#[tauri::command]
fn get_server_info(state: State<'_, SharedState>) -> ServerInfo {
    let port = state.server_port;
    ServerInfo {
        port,
        base_url: format!("http://localhost:{port}"),
        overlay_url: format!("http://localhost:{port}/overlay"),
        ws_url: format!("ws://localhost:{port}/ws"),
    }
}

#[tauri::command]
fn get_avatar_state(state: State<'_, SharedState>) -> AvatarState {
    state.snapshot()
}

#[tauri::command]
fn update_mouth(
    mouth_open: f32,
    state: State<'_, SharedState>,
    app: AppHandle,
) -> AvatarState {
    let updated = state.set_mouth_open(mouth_open);
    let _ = app.emit("avatar-state-changed", &updated);
    updated
}

#[tauri::command]
fn set_expression(
    expression: String,
    state: State<'_, SharedState>,
    app: AppHandle,
) -> AvatarState {
    let updated = state.set_expression(expression);
    let _ = app.emit("avatar-state-changed", &updated);
    updated
}

#[tauri::command]
fn set_tracking_config(
    enabled: bool,
    intensity: f32,
    state: State<'_, SharedState>,
    app: AppHandle,
) -> AvatarState {
    let updated = state.set_tracking_config(enabled, intensity);
    let _ = app.emit("avatar-state-changed", &updated);
    updated
}

#[tauri::command]
fn list_avatars(state: State<'_, SharedState>) -> AvatarCatalog {
    state.catalog()
}

#[tauri::command]
fn reload_avatars(state: State<'_, SharedState>, app: AppHandle) -> AvatarCatalog {
    let (catalog, updated_state) = state.reload_avatars();
    let _ = app.emit("avatars-updated", &catalog);
    let _ = app.emit("avatar-state-changed", &updated_state);
    catalog
}

#[tauri::command]
fn select_avatar(
    avatar_id: String,
    state: State<'_, SharedState>,
    app: AppHandle,
) -> AvatarState {
    let updated = state.set_avatar(avatar_id);
    let _ = app.emit("avatar-state-changed", &updated);
    updated
}

#[tauri::command]
fn export_avatar_template(
    kind: String,
    state: State<'_, SharedState>,
    app: AppHandle,
) -> Result<AvatarCatalog, String> {
    let created_id = export_template(&state.avatars_dir, &kind)?;
    let (catalog, _) = state.reload_avatars();
    let updated_state = state.set_avatar(created_id);
    let _ = app.emit("avatars-updated", &catalog);
    let _ = app.emit("avatar-state-changed", &updated_state);
    Ok(catalog)
}

#[tauri::command]
fn open_avatars_folder(state: State<'_, SharedState>) -> Result<(), String> {
    std::fs::create_dir_all(&state.avatars_dir).map_err(|e| e.to_string())?;
    let dir = &state.avatars_dir;

    #[cfg(target_os = "macos")]
    let status = Command::new("open").arg(dir).status();

    #[cfg(target_os = "windows")]
    let status = Command::new("explorer").arg(dir).status();

    #[cfg(all(unix, not(target_os = "macos")))]
    let status = Command::new("xdg-open").arg(dir).status();

    status
        .map_err(|e| e.to_string())
        .and_then(|s| {
            if s.success() {
                Ok(())
            } else {
                Err(format!("Failed to open folder: exit code {:?}", s.code()))
            }
        })
}

#[tauri::command]
fn toggle_overlay_window(app: AppHandle) -> Result<OverlayStatus, String> {
    if let Some(existing) = app.get_webview_window("overlay") {
        existing.close().map_err(|e| e.to_string())?;
        return Ok(OverlayStatus {
            open: false,
            click_through: false,
        });
    }

    let builder = WebviewWindowBuilder::new(
        &app,
        "overlay",
        WebviewUrl::App("index.html?mode=overlay".into()),
    )
    .title("VoxPuppet Overlay")
    .inner_size(360.0, 360.0)
    .transparent(true)
    .decorations(false)
    .always_on_top(true)
    .shadow(false)
    .resizable(true);

    builder.build().map_err(|e| e.to_string())?;

    Ok(OverlayStatus {
        open: true,
        click_through: false,
    })
}

#[tauri::command]
fn set_overlay_click_through(app: AppHandle, ignore: bool) -> Result<OverlayStatus, String> {
    if let Some(window) = app.get_webview_window("overlay") {
        window
            .set_ignore_cursor_events(ignore)
            .map_err(|e| e.to_string())?;
        Ok(OverlayStatus {
            open: true,
            click_through: ignore,
        })
    } else {
        Ok(OverlayStatus {
            open: false,
            click_through: false,
        })
    }
}

#[tauri::command]
fn get_overlay_status(app: AppHandle) -> OverlayStatus {
    OverlayStatus {
        open: app.get_webview_window("overlay").is_some(),
        click_through: false,
    }
}

fn spawn_cursor_tracker(state: SharedState, app_handle: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_millis(33));
        let mut smooth_x: f32 = 0.0;
        let mut smooth_y: f32 = 0.0;

        loop {
            interval.tick().await;

            let snapshot = state.snapshot();
            if !snapshot.tracking_enabled {
                smooth_x = 0.0;
                smooth_y = 0.0;
                continue;
            }

            let Ok(pos) = app_handle.cursor_position() else {
                continue;
            };

            let monitor = app_handle
                .monitor_from_point(pos.x, pos.y)
                .ok()
                .flatten()
                .or_else(|| app_handle.primary_monitor().ok().flatten());

            let Some(mon) = monitor else {
                continue;
            };

            let mon_pos = mon.position();
            let mon_size = mon.size();
            let w = mon_size.width.max(1) as f64;
            let h = mon_size.height.max(1) as f64;

            let target_x = (((pos.x - mon_pos.x as f64) / w) * 2.0 - 1.0).clamp(-1.0, 1.0) as f32;
            let target_y = (((pos.y - mon_pos.y as f64) / h) * 2.0 - 1.0).clamp(-1.0, 1.0) as f32;

            smooth_x += (target_x - smooth_x) * 0.28;
            smooth_y += (target_y - smooth_y) * 0.28;

            if let Some(updated) = state.set_look(smooth_x, smooth_y) {
                let _ = app_handle.emit("avatar-state-changed", &updated);
            }
        }
    });
}

fn spawn_avatar_watcher(avatars_dir: PathBuf, state: SharedState, app_handle: AppHandle) {
    std::thread::spawn(move || {
        let (tx, rx) = mpsc::channel::<notify::Result<Event>>();
        let Ok(mut watcher) = notify::recommended_watcher(move |res| {
            let _ = tx.send(res);
        }) else {
            eprintln!("Failed to initialize avatar folder watcher");
            return;
        };

        if let Err(err) = watcher.watch(&avatars_dir, RecursiveMode::Recursive) {
            eprintln!("Failed to watch avatars directory {avatars_dir:?}: {err}");
            return;
        }

        let debounce = Duration::from_millis(250);
        let mut last_reload = Instant::now() - debounce;

        while let Ok(event) = rx.recv() {
            if event.is_err() {
                continue;
            }
            // Drain bursts of filesystem events before reloading.
            while rx.recv_timeout(Duration::from_millis(120)).is_ok() {}

            if last_reload.elapsed() < debounce {
                continue;
            }
            last_reload = Instant::now();

            let (catalog, updated_state) = state.reload_avatars();
            let _ = app_handle.emit("avatars-updated", &catalog);
            let _ = app_handle.emit("avatar-state-changed", &updated_state);
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let shortcut_neutral = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Digit1);
    let shortcut_happy = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Digit2);
    let shortcut_surprised =
        Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Digit3);
    let shortcut_angry = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Digit4);

    let shortcut_plugin = tauri_plugin_global_shortcut::Builder::new()
        .with_handler(move |app, shortcut, event| {
            if event.state() != ShortcutState::Pressed {
                return;
            }
            let expression = if shortcut == &shortcut_neutral {
                Some("neutral")
            } else if shortcut == &shortcut_happy {
                Some("happy")
            } else if shortcut == &shortcut_surprised {
                Some("surprised")
            } else if shortcut == &shortcut_angry {
                Some("angry")
            } else {
                None
            };

            if let Some(expr) = expression {
                if let Some(state) = app.try_state::<SharedState>() {
                    let updated = state.set_expression(expr.to_string());
                    let _ = app.emit("avatar-state-changed", &updated);
                }
            }
        })
        .build();

    tauri::Builder::default()
        .plugin(shortcut_plugin)
        .setup(move |app| {
            let avatars_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("voxpuppet"))
                .join("avatars");
            let _ = std::fs::create_dir_all(&avatars_dir);

            let shared_state = SharedState::new(DEFAULT_SERVER_PORT, avatars_dir.clone());
            app.manage(shared_state.clone());

            let shortcuts = [
                shortcut_neutral,
                shortcut_happy,
                shortcut_surprised,
                shortcut_angry,
            ];
            for sc in shortcuts {
                if let Err(err) = app.global_shortcut().register(sc) {
                    eprintln!("Failed to register global shortcut {sc:?}: {err}");
                }
            }

            let server_state = shared_state.clone();
            tauri::async_runtime::spawn(async move {
                server::run_server(server_state).await;
            });

            spawn_avatar_watcher(avatars_dir, shared_state.clone(), app.handle().clone());
            spawn_cursor_tracker(shared_state, app.handle().clone());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_server_info,
            get_avatar_state,
            update_mouth,
            set_expression,
            set_tracking_config,
            list_avatars,
            reload_avatars,
            select_avatar,
            export_avatar_template,
            open_avatars_folder,
            toggle_overlay_window,
            set_overlay_click_through,
            get_overlay_status
        ])
        .run(tauri::generate_context!())
        .expect("error while running VoxPuppet application");
}

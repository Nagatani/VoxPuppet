mod server;
mod state;

use serde::Serialize;
use state::{AvatarState, SharedState};
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const DEFAULT_SERVER_PORT: u16 = 14200;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ServerInfo {
    port: u16,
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let shared_state = SharedState::new(DEFAULT_SERVER_PORT);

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

    let server_state = shared_state.clone();

    tauri::Builder::default()
        .manage(shared_state)
        .plugin(shortcut_plugin)
        .setup(move |app| {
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

            tauri::async_runtime::spawn(async move {
                server::run_server(server_state).await;
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_server_info,
            get_avatar_state,
            update_mouth,
            set_expression,
            toggle_overlay_window,
            set_overlay_click_through,
            get_overlay_status
        ])
        .run(tauri::generate_context!())
        .expect("error while running VoxPuppet application");
}

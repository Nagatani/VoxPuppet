use crate::avatars::{builtin_avatar_asset, content_type_for, resolve_safe_asset_path};
use crate::state::{AvatarStatePatch, SharedState};
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path as AxumPath, State,
    },
    http::{header, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    routing::get,
    Json, Router,
};
use futures_util::{SinkExt, StreamExt};
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;

const OVERLAY_HTML: &str = include_str!("../assets/overlay.html");

pub fn create_router(shared_state: SharedState) -> Router {
    Router::new()
        .route("/", get(|| async { Redirect::temporary("/overlay") }))
        .route("/overlay", get(overlay_handler))
        .route("/api/state", get(state_handler))
        .route("/api/avatars", get(avatars_handler))
        .route("/builtin-avatar/{file_name}", get(builtin_asset_handler))
        .route("/avatars/{avatar_id}/{*file_path}", get(avatar_asset_handler))
        .route("/ws", get(ws_handler))
        .layer(CorsLayer::permissive())
        .with_state(shared_state)
}

pub async fn run_server(shared_state: SharedState) {
    let port = shared_state.server_port;
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let app = create_router(shared_state);

    match tokio::net::TcpListener::bind(addr).await {
        Ok(listener) => {
            println!("VoxPuppet local server listening on http://localhost:{port}");
            if let Err(err) = axum::serve(listener, app).await {
                eprintln!("VoxPuppet local server error: {err}");
            }
        }
        Err(err) => {
            eprintln!("Failed to bind VoxPuppet local server on {addr}: {err}");
        }
    }
}

async fn overlay_handler() -> Html<&'static str> {
    Html(OVERLAY_HTML)
}

async fn state_handler(State(state): State<SharedState>) -> impl IntoResponse {
    Json(state.snapshot())
}

async fn avatars_handler(State(state): State<SharedState>) -> impl IntoResponse {
    Json(state.catalog())
}

async fn builtin_asset_handler(AxumPath(file_name): AxumPath<String>) -> Response {
    let Some(bytes) = builtin_avatar_asset(&file_name) else {
        return (StatusCode::NOT_FOUND, "Not Found").into_response();
    };
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "image/webp"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        bytes,
    )
        .into_response()
}

async fn avatar_asset_handler(
    AxumPath((avatar_id, file_path)): AxumPath<(String, String)>,
    State(state): State<SharedState>,
) -> Response {
    let Some(full_path) = resolve_safe_asset_path(&state.avatars_dir, &avatar_id, &file_path)
    else {
        return (StatusCode::NOT_FOUND, "Not Found").into_response();
    };

    match tokio::fs::read(&full_path).await {
        Ok(bytes) => {
            let content_type = content_type_for(&full_path);
            (
                StatusCode::OK,
                [
                    (header::CONTENT_TYPE, content_type),
                    (header::CACHE_CONTROL, "no-cache"),
                ],
                bytes,
            )
                .into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "Not Found").into_response(),
    }
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<SharedState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: SharedState) {
    let (mut sender, mut receiver) = socket.split();

    // Send initial state snapshot immediately upon connect.
    if let Ok(initial_json) = serde_json::to_string(&state.snapshot()) {
        if sender.send(Message::Text(initial_json.into())).await.is_err() {
            return;
        }
    }

    let mut rx = state.subscribe();

    // Broadcast updates from SharedState to this WebSocket client.
    let mut send_task = tokio::spawn(async move {
        loop {
            match rx.recv().await {
                Ok(snapshot) => {
                    if let Ok(json) = serde_json::to_string(&snapshot) {
                        if sender.send(Message::Text(json.into())).await.is_err() {
                            break;
                        }
                    }
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            }
        }
    });

    // Also accept optional JSON state patches from WebSocket clients.
    let recv_state = state.clone();
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                Message::Text(text) => {
                    if let Ok(patch) = serde_json::from_str::<AvatarStatePatch>(text.as_str()) {
                        recv_state.apply_patch(patch);
                    }
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
    });

    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avatars::export_template;
    use std::time::{SystemTime, UNIX_EPOCH};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[tokio::test]
    async fn overlay_state_and_avatar_asset_endpoints_work() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let avatars_dir = std::env::temp_dir().join(format!("voxpuppet_srv_{nanos}"));
        export_template(&avatars_dir, "layered").unwrap();

        let state = SharedState::new(0, avatars_dir.clone());
        let mut rx = state.subscribe();

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind ephemeral port");
        let addr = listener.local_addr().expect("local addr");

        let app = create_router(state.clone());
        let server_task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        // Update state and verify broadcast channel receives it.
        state.set_expression("happy".to_string());
        state.set_mouth_open(0.75);
        state.set_avatar("sample-layered".to_string());
        let first = rx.recv().await.expect("first broadcast");
        assert_eq!(first.expression, "happy");
        let second = rx.recv().await.expect("second broadcast");
        assert!((second.mouth_open - 0.75).abs() < f32::EPSILON);
        let third = rx.recv().await.expect("third broadcast");
        assert_eq!(third.avatar_id, "sample-layered");

        // Verify GET /api/state
        let mut stream = tokio::net::TcpStream::connect(addr).await.expect("connect");
        stream
            .write_all(b"GET /api/state HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await
            .expect("write");
        let mut resp = String::new();
        stream.read_to_string(&mut resp).await.expect("read");
        assert!(resp.contains("200 OK"), "unexpected response: {resp}");
        assert!(resp.contains("\"expression\":\"happy\""), "body: {resp}");
        assert!(resp.contains("\"avatarId\":\"sample-layered\""), "body: {resp}");

        // Verify GET /api/avatars
        let mut stream_av = tokio::net::TcpStream::connect(addr).await.expect("connect");
        stream_av
            .write_all(b"GET /api/avatars HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await
            .expect("write");
        let mut av_resp = String::new();
        stream_av.read_to_string(&mut av_resp).await.expect("read");
        assert!(av_resp.contains("200 OK"));
        assert!(av_resp.contains("sample-layered"));

        // Verify GET /avatars/sample-layered/base.svg
        let mut stream_asset = tokio::net::TcpStream::connect(addr).await.expect("connect");
        stream_asset
            .write_all(
                b"GET /avatars/sample-layered/base.svg HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
            )
            .await
            .expect("write");
        let mut asset_resp = String::new();
        stream_asset
            .read_to_string(&mut asset_resp)
            .await
            .expect("read");
        assert!(asset_resp.contains("200 OK"));
        assert!(asset_resp.contains("image/svg+xml"));

        // Verify GET /overlay
        let mut stream2 = tokio::net::TcpStream::connect(addr).await.expect("connect");
        stream2
            .write_all(b"GET /overlay HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await
            .expect("write");
        let mut html_resp = String::new();
        stream2.read_to_string(&mut html_resp).await.expect("read");
        assert!(html_resp.contains("200 OK"));
        assert!(html_resp.contains("background: transparent"));

        server_task.abort();
        let _ = std::fs::remove_dir_all(&avatars_dir);
    }
}

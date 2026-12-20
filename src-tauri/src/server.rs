use crate::state::{AvatarStatePatch, SharedState};
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::{Html, IntoResponse, Redirect},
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
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[tokio::test]
    async fn overlay_and_state_endpoints_work() {
        let state = SharedState::new(0);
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
        let first = rx.recv().await.expect("first broadcast");
        assert_eq!(first.expression, "happy");
        let second = rx.recv().await.expect("second broadcast");
        assert!((second.mouth_open - 0.75).abs() < f32::EPSILON);

        // Verify GET /api/state returns updated JSON.
        let mut stream = tokio::net::TcpStream::connect(addr).await.expect("connect");
        stream
            .write_all(b"GET /api/state HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await
            .expect("write");
        let mut resp = String::new();
        stream.read_to_string(&mut resp).await.expect("read");
        assert!(resp.contains("200 OK"), "unexpected response: {resp}");
        assert!(resp.contains("\"expression\":\"happy\""), "body: {resp}");
        assert!(resp.contains("\"mouthOpen\":0.75"), "body: {resp}");

        // Verify GET /overlay returns transparent HTML page.
        let mut stream2 = tokio::net::TcpStream::connect(addr).await.expect("connect");
        stream2
            .write_all(b"GET /overlay HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await
            .expect("write");
        let mut html_resp = String::new();
        stream2.read_to_string(&mut html_resp).await.expect("read");
        assert!(html_resp.contains("200 OK"));
        assert!(html_resp.contains("background: transparent"));
        assert!(html_resp.contains("VoxPuppet OBS Overlay"));

        server_task.abort();
    }
}


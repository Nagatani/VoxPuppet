use serde::{Deserialize, Serialize};
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::broadcast;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvatarState {
    pub mouth_open: f32,
    pub expression: String,
    pub updated_at: u64,
}

impl Default for AvatarState {
    fn default() -> Self {
        Self {
            mouth_open: 0.0,
            expression: "neutral".to_string(),
            updated_at: current_millis(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvatarStatePatch {
    pub mouth_open: Option<f32>,
    pub expression: Option<String>,
}

#[derive(Clone)]
pub struct SharedState {
    inner: Arc<RwLock<AvatarState>>,
    tx: broadcast::Sender<AvatarState>,
    pub server_port: u16,
}

impl SharedState {
    pub fn new(server_port: u16) -> Self {
        let (tx, _) = broadcast::channel(64);
        Self {
            inner: Arc::new(RwLock::new(AvatarState::default())),
            tx,
            server_port,
        }
    }

    pub fn snapshot(&self) -> AvatarState {
        self.inner
            .read()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    pub fn subscribe(&self) -> broadcast::Receiver<AvatarState> {
        self.tx.subscribe()
    }

    pub fn set_mouth_open(&self, value: f32) -> AvatarState {
        let clamped = value.clamp(0.0, 1.0);
        let updated = {
            let mut guard = self.inner.write().expect("AvatarState lock poisoned");
            guard.mouth_open = clamped;
            guard.updated_at = current_millis();
            guard.clone()
        };
        let _ = self.tx.send(updated.clone());
        updated
    }

    pub fn set_expression(&self, expression: String) -> AvatarState {
        let normalized = normalize_expression(&expression);
        let updated = {
            let mut guard = self.inner.write().expect("AvatarState lock poisoned");
            guard.expression = normalized;
            guard.updated_at = current_millis();
            guard.clone()
        };
        let _ = self.tx.send(updated.clone());
        updated
    }

    pub fn apply_patch(&self, patch: AvatarStatePatch) -> AvatarState {
        let updated = {
            let mut guard = self.inner.write().expect("AvatarState lock poisoned");
            if let Some(mouth) = patch.mouth_open {
                guard.mouth_open = mouth.clamp(0.0, 1.0);
            }
            if let Some(expr) = patch.expression {
                guard.expression = normalize_expression(&expr);
            }
            guard.updated_at = current_millis();
            guard.clone()
        };
        let _ = self.tx.send(updated.clone());
        updated
    }
}

fn normalize_expression(expr: &str) -> String {
    match expr.trim().to_lowercase().as_str() {
        "neutral" | "happy" | "surprised" | "angry" => expr.trim().to_lowercase(),
        _ => "neutral".to_string(),
    }
}

fn current_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

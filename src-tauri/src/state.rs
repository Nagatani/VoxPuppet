use crate::avatars::{scan_avatars, AvatarCatalog, BUILTIN_AVATAR_ID};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::broadcast;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvatarState {
    pub mouth_open: f32,
    pub expression: String,
    pub avatar_id: String,
    pub avatar_revision: u64,
    pub updated_at: u64,
}

impl Default for AvatarState {
    fn default() -> Self {
        Self {
            mouth_open: 0.0,
            expression: "neutral".to_string(),
            avatar_id: BUILTIN_AVATAR_ID.to_string(),
            avatar_revision: 1,
            updated_at: current_millis(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvatarStatePatch {
    pub mouth_open: Option<f32>,
    pub expression: Option<String>,
    pub avatar_id: Option<String>,
}

#[derive(Clone)]
pub struct SharedState {
    inner: Arc<RwLock<AvatarState>>,
    catalog: Arc<RwLock<AvatarCatalog>>,
    tx: broadcast::Sender<AvatarState>,
    pub avatars_dir: PathBuf,
    pub server_port: u16,
}

impl SharedState {
    pub fn new(server_port: u16, avatars_dir: PathBuf) -> Self {
        let (tx, _) = broadcast::channel(64);
        let initial_catalog = scan_avatars(&avatars_dir, 1);
        Self {
            inner: Arc::new(RwLock::new(AvatarState::default())),
            catalog: Arc::new(RwLock::new(initial_catalog)),
            tx,
            avatars_dir,
            server_port,
        }
    }

    pub fn snapshot(&self) -> AvatarState {
        self.inner
            .read()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    pub fn catalog(&self) -> AvatarCatalog {
        self.catalog
            .read()
            .map(|guard| guard.clone())
            .unwrap_or_else(|_| scan_avatars(&self.avatars_dir, 1))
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

    pub fn set_avatar(&self, avatar_id: String) -> AvatarState {
        let exists = self
            .catalog()
            .avatars
            .iter()
            .any(|a| a.id == avatar_id);
        let next_id = if exists {
            avatar_id
        } else {
            BUILTIN_AVATAR_ID.to_string()
        };

        let updated = {
            let mut guard = self.inner.write().expect("AvatarState lock poisoned");
            guard.avatar_id = next_id;
            guard.updated_at = current_millis();
            guard.clone()
        };
        let _ = self.tx.send(updated.clone());
        updated
    }

    pub fn reload_avatars(&self) -> (AvatarCatalog, AvatarState) {
        let next_revision = {
            let guard = self.inner.read().expect("AvatarState lock poisoned");
            guard.avatar_revision.saturating_add(1)
        };

        let next_catalog = scan_avatars(&self.avatars_dir, next_revision);
        {
            let mut cat_guard = self.catalog.write().expect("AvatarCatalog lock poisoned");
            *cat_guard = next_catalog.clone();
        }

        let updated_state = {
            let mut guard = self.inner.write().expect("AvatarState lock poisoned");
            if !next_catalog.avatars.iter().any(|a| a.id == guard.avatar_id) {
                guard.avatar_id = BUILTIN_AVATAR_ID.to_string();
            }
            guard.avatar_revision = next_revision;
            guard.updated_at = current_millis();
            guard.clone()
        };

        let _ = self.tx.send(updated_state.clone());
        (next_catalog, updated_state)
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
            if let Some(avatar_id) = patch.avatar_id {
                if self.catalog().avatars.iter().any(|a| a.id == avatar_id) {
                    guard.avatar_id = avatar_id;
                }
            }
            guard.updated_at = current_millis();
            guard.clone()
        };
        let _ = self.tx.send(updated.clone());
        updated
    }
}

fn normalize_expression(expr: &str) -> String {
    let trimmed = expr.trim().to_lowercase();
    if trimmed.is_empty()
        || !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return "neutral".to_string();
    }
    trimmed
}

fn current_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

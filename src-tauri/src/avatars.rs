use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Component, Path, PathBuf};

pub const DEFAULT_AVATAR_ID: &str = "builtin-anime";
pub const BUILTIN_AVATAR_ID: &str = "builtin-svg";
const IMAGE_EXTENSIONS: [&str; 5] = ["png", "webp", "svg", "apng", "gif"];

pub fn builtin_avatar_asset(file_name: &str) -> Option<&'static [u8]> {
    match file_name {
        "base.webp" => Some(include_bytes!("../assets/default-avatar/base.webp")),
        "pupils.webp" => Some(include_bytes!("../assets/default-avatar/pupils.webp")),
        "eye_mask.webp" => Some(include_bytes!("../assets/default-avatar/eye_mask.webp")),
        "eyes_blink.webp" => Some(include_bytes!("../assets/default-avatar/eyes_blink.webp")),
        "mouth_open.webp" => Some(include_bytes!("../assets/default-avatar/mouth_open.webp")),
        "expr_happy.webp" => Some(include_bytes!("../assets/default-avatar/expr_happy.webp")),
        "expr_surprised.webp" => Some(include_bytes!("../assets/default-avatar/expr_surprised.webp")),
        "expr_angry.webp" => Some(include_bytes!("../assets/default-avatar/expr_angry.webp")),
        _ => None,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AvatarMode {
    Builtin,
    Layered,
    Sprite,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvatarAnimationConfig {
    #[serde(default = "default_idle_bob")]
    pub idle_bob: bool,
    #[serde(default = "default_idle_bob_amplitude")]
    pub idle_bob_amplitude: f32,
    #[serde(default = "default_talk_bounce")]
    pub talk_bounce: f32,
}

fn default_idle_bob() -> bool {
    true
}
fn default_idle_bob_amplitude() -> f32 {
    2.5
}
fn default_talk_bounce() -> f32 {
    5.0
}

impl Default for AvatarAnimationConfig {
    fn default() -> Self {
        Self {
            idle_bob: default_idle_bob(),
            idle_bob_amplitude: default_idle_bob_amplitude(),
            talk_bounce: default_talk_bounce(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartOffset {
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvatarOffsets {
    #[serde(default)]
    pub back_hair: PartOffset,
    #[serde(default)]
    pub base: PartOffset,
    #[serde(default)]
    pub eyes: PartOffset,
    #[serde(default)]
    pub pupils: PartOffset,
    #[serde(default)]
    pub mouth: PartOffset,
    #[serde(default)]
    pub front_hair: PartOffset,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParallaxRange {
    pub x: f32,
    pub y: f32,
}

fn default_tilt_deg() -> f32 {
    2.0
}
fn default_parallax_back_hair() -> ParallaxRange {
    ParallaxRange { x: -4.0, y: -2.0 }
}
fn default_parallax_base() -> ParallaxRange {
    ParallaxRange { x: 4.0, y: 2.5 }
}
fn default_parallax_eyes() -> ParallaxRange {
    ParallaxRange { x: 7.0, y: 4.5 }
}
fn default_parallax_pupils() -> ParallaxRange {
    ParallaxRange { x: 13.0, y: 8.0 }
}
fn default_parallax_mouth() -> ParallaxRange {
    ParallaxRange { x: 6.0, y: 4.0 }
}
fn default_parallax_front_hair() -> ParallaxRange {
    ParallaxRange { x: 6.5, y: 3.5 }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvatarTrackingConfig {
    #[serde(default = "default_tilt_deg")]
    pub tilt_deg: f32,
    #[serde(default = "default_parallax_back_hair")]
    pub back_hair: ParallaxRange,
    #[serde(default = "default_parallax_base")]
    pub base: ParallaxRange,
    #[serde(default = "default_parallax_eyes")]
    pub eyes: ParallaxRange,
    #[serde(default = "default_parallax_pupils")]
    pub pupils: ParallaxRange,
    #[serde(default = "default_parallax_mouth")]
    pub mouth: ParallaxRange,
    #[serde(default = "default_parallax_front_hair")]
    pub front_hair: ParallaxRange,
}

impl Default for AvatarTrackingConfig {
    fn default() -> Self {
        Self {
            tilt_deg: default_tilt_deg(),
            back_hair: default_parallax_back_hair(),
            base: default_parallax_base(),
            eyes: default_parallax_eyes(),
            pupils: default_parallax_pupils(),
            mouth: default_parallax_mouth(),
            front_hair: default_parallax_front_hair(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpressionOption {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub shortcut: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayeredParts {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub back_hair: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eyes_open: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pupils: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eye_mask: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eyes_blink: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mouth_closed: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mouth_half: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mouth_open: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub front_hair: Option<String>,
}

impl LayeredParts {
    fn is_empty(&self) -> bool {
        self.back_hair.is_none()
            && self.base.is_none()
            && self.eyes_open.is_none()
            && self.pupils.is_none()
            && self.eye_mask.is_none()
            && self.eyes_blink.is_none()
            && self.mouth_closed.is_none()
            && self.mouth_half.is_none()
            && self.mouth_open.is_none()
            && self.front_hair.is_none()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpriteParts {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub talk: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle_blink: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub talk_blink: Option<String>,
}

impl SpriteParts {
    fn is_empty(&self) -> bool {
        self.idle.is_none()
            && self.talk.is_none()
            && self.idle_blink.is_none()
            && self.talk_blink.is_none()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvatarManifest {
    pub id: String,
    pub name: String,
    pub mode: AvatarMode,
    pub animation: AvatarAnimationConfig,
    pub offsets: AvatarOffsets,
    pub tracking: AvatarTrackingConfig,
    pub expressions: Vec<ExpressionOption>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layered: Option<LayeredParts>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub layered_expressions: HashMap<String, LayeredParts>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sprite: Option<SpriteParts>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub sprite_expressions: HashMap<String, SpriteParts>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvatarCatalog {
    pub avatars_dir: String,
    pub revision: u64,
    pub avatars: Vec<AvatarManifest>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawAvatarConfig {
    name: Option<String>,
    mode: Option<String>,
    animation: Option<AvatarAnimationConfig>,
    offsets: Option<AvatarOffsets>,
    tracking: Option<AvatarTrackingConfig>,
    expressions: Option<Vec<ExpressionOption>>,
}

pub fn default_expressions() -> Vec<ExpressionOption> {
    vec![
        ExpressionOption {
            id: "neutral".to_string(),
            label: "通常".to_string(),
            shortcut: Some("Ctrl+Shift+1".to_string()),
        },
        ExpressionOption {
            id: "happy".to_string(),
            label: "笑顔".to_string(),
            shortcut: Some("Ctrl+Shift+2".to_string()),
        },
        ExpressionOption {
            id: "surprised".to_string(),
            label: "驚き".to_string(),
            shortcut: Some("Ctrl+Shift+3".to_string()),
        },
        ExpressionOption {
            id: "angry".to_string(),
            label: "怒り".to_string(),
            shortcut: Some("Ctrl+Shift+4".to_string()),
        },
    ]
}

pub fn builtin_anime_manifest() -> AvatarManifest {
    let mut layered_expressions = HashMap::new();
    layered_expressions.insert(
        "happy".to_string(),
        LayeredParts {
            base: Some("/builtin-avatar/expr_happy.webp".to_string()),
            mouth_open: Some("/builtin-avatar/mouth_open.webp".to_string()),
            ..Default::default()
        },
    );
    layered_expressions.insert(
        "surprised".to_string(),
        LayeredParts {
            base: Some("/builtin-avatar/expr_surprised.webp".to_string()),
            mouth_open: Some("/builtin-avatar/mouth_open.webp".to_string()),
            ..Default::default()
        },
    );
    layered_expressions.insert(
        "angry".to_string(),
        LayeredParts {
            base: Some("/builtin-avatar/expr_angry.webp".to_string()),
            mouth_open: Some("/builtin-avatar/mouth_open.webp".to_string()),
            ..Default::default()
        },
    );

    AvatarManifest {
        id: DEFAULT_AVATAR_ID.to_string(),
        name: "デフォルト アニメアバター".to_string(),
        mode: AvatarMode::Layered,
        animation: AvatarAnimationConfig {
            idle_bob: true,
            idle_bob_amplitude: 2.0,
            talk_bounce: 4.5,
        },
        offsets: AvatarOffsets::default(),
        tracking: AvatarTrackingConfig {
            tilt_deg: 1.2,
            back_hair: ParallaxRange { x: -2.0, y: -1.0 },
            base: ParallaxRange { x: 1.5, y: 1.0 },
            eyes: ParallaxRange { x: 1.5, y: 1.0 },
            pupils: ParallaxRange { x: 12.5, y: 7.0 },
            mouth: ParallaxRange { x: 1.5, y: 1.0 },
            front_hair: ParallaxRange { x: 2.5, y: 1.5 },
        },
        expressions: default_expressions(),
        layered: Some(LayeredParts {
            base: Some("/builtin-avatar/base.webp".to_string()),
            pupils: Some("/builtin-avatar/pupils.webp".to_string()),
            eye_mask: Some("/builtin-avatar/eye_mask.webp".to_string()),
            eyes_blink: Some("/builtin-avatar/eyes_blink.webp".to_string()),
            mouth_open: Some("/builtin-avatar/mouth_open.webp".to_string()),
            ..Default::default()
        }),
        layered_expressions,
        sprite: None,
        sprite_expressions: HashMap::new(),
    }
}

pub fn builtin_avatar_manifest() -> AvatarManifest {
    AvatarManifest {
        id: BUILTIN_AVATAR_ID.to_string(),
        name: "シンプル SVG アバター".to_string(),
        mode: AvatarMode::Builtin,
        animation: AvatarAnimationConfig::default(),
        offsets: AvatarOffsets::default(),
        tracking: AvatarTrackingConfig::default(),
        expressions: default_expressions(),
        layered: None,
        layered_expressions: HashMap::new(),
        sprite: None,
        sprite_expressions: HashMap::new(),
    }
}

pub fn scan_avatars(avatars_dir: &Path, revision: u64) -> AvatarCatalog {
    let mut avatars = vec![builtin_anime_manifest(), builtin_avatar_manifest()];

    if let Ok(entries) = fs::read_dir(avatars_dir) {
        let mut subdirs: Vec<PathBuf> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        subdirs.sort();

        for dir in subdirs {
            if let Some(manifest) = scan_single_avatar(&dir) {
                avatars.push(manifest);
            }
        }
    }

    AvatarCatalog {
        avatars_dir: avatars_dir.to_string_lossy().to_string(),
        revision,
        avatars,
    }
}

fn scan_single_avatar(dir: &Path) -> Option<AvatarManifest> {
    let folder_name = dir.file_name()?.to_string_lossy().to_string();
    if folder_name.starts_with('.')
        || folder_name == BUILTIN_AVATAR_ID
        || folder_name == DEFAULT_AVATAR_ID
    {
        return None;
    }

    let raw_config: RawAvatarConfig = dir
        .join("avatar.json")
        .exists()
        .then(|| fs::read_to_string(dir.join("avatar.json")).ok())
        .flatten()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    let url_prefix = format!("/avatars/{folder_name}");
    let root_layered = scan_layered_parts(dir, &url_prefix, "");
    let root_sprite = scan_sprite_parts(dir, &url_prefix, "", "");

    let explicit_mode = raw_config
        .mode
        .as_deref()
        .map(|m| m.trim().to_lowercase());

    let mode = match explicit_mode.as_deref() {
        Some("layered") => AvatarMode::Layered,
        Some("sprite") => AvatarMode::Sprite,
        _ => {
            if root_layered.base.is_some() {
                AvatarMode::Layered
            } else if root_sprite.idle.is_some() || root_sprite.talk.is_some() {
                AvatarMode::Sprite
            } else if !root_layered.is_empty() {
                AvatarMode::Layered
            } else {
                return None;
            }
        }
    };

    let mut layered_expressions: HashMap<String, LayeredParts> = HashMap::new();
    let mut sprite_expressions: HashMap<String, SpriteParts> = HashMap::new();
    let mut discovered_expr_ids: Vec<String> = Vec::new();

    if let Ok(entries) = fs::read_dir(dir) {
        let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
        paths.sort();

        for path in paths {
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };

            if path.is_dir() {
                if let Some(expr_id) = name.strip_prefix("expr_") {
                    let expr_id = expr_id.trim().to_lowercase();
                    if expr_id.is_empty() {
                        continue;
                    }
                    let rel_prefix = format!("{name}/");
                    match mode {
                        AvatarMode::Layered => {
                            let parts = scan_layered_parts(&path, &url_prefix, &rel_prefix);
                            if !parts.is_empty() {
                                layered_expressions.insert(expr_id.clone(), parts);
                                discovered_expr_ids.push(expr_id);
                            }
                        }
                        AvatarMode::Sprite => {
                            let parts = scan_sprite_parts(&path, &url_prefix, &rel_prefix, "");
                            if !parts.is_empty() {
                                sprite_expressions.insert(expr_id.clone(), parts);
                                discovered_expr_ids.push(expr_id);
                            }
                        }
                        AvatarMode::Builtin => {}
                    }
                }
            } else if path.is_file() {
                // Flat override support: expr_<id>.png (layered base override) or <id>_idle.png (sprite)
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                if !IMAGE_EXTENSIONS.contains(&ext.as_str()) {
                    continue;
                }

                if mode == AvatarMode::Layered {
                    if let Some(expr_id) = stem.strip_prefix("expr_") {
                        let expr_id = expr_id.trim().to_string();
                        if !expr_id.is_empty() {
                            let entry = layered_expressions.entry(expr_id.clone()).or_default();
                            if entry.base.is_none() {
                                entry.base = Some(format!("{url_prefix}/{name}"));
                                discovered_expr_ids.push(expr_id);
                            }
                        }
                    }
                } else if mode == AvatarMode::Sprite {
                    for suffix in ["_idle", "_talk", "_idle_blink", "_talk_blink"] {
                        if let Some(expr_id) = stem.strip_suffix(suffix) {
                            let expr_id = expr_id.trim().to_string();
                            if expr_id.is_empty() {
                                continue;
                            }
                            let prefix = format!("{expr_id}_");
                            let parts = scan_sprite_parts(dir, &url_prefix, "", &prefix);
                            if !parts.is_empty() && !sprite_expressions.contains_key(&expr_id) {
                                sprite_expressions.insert(expr_id.clone(), parts);
                                discovered_expr_ids.push(expr_id);
                            }
                        }
                    }
                }
            }
        }
    }

    let expressions = merge_expressions(raw_config.expressions, &discovered_expr_ids);

    Some(AvatarManifest {
        id: folder_name.clone(),
        name: raw_config.name.unwrap_or(folder_name),
        mode: mode.clone(),
        animation: raw_config.animation.unwrap_or_default(),
        offsets: raw_config.offsets.unwrap_or_default(),
        tracking: raw_config.tracking.unwrap_or_default(),
        expressions,
        layered: (mode == AvatarMode::Layered).then_some(root_layered),
        layered_expressions,
        sprite: (mode == AvatarMode::Sprite).then_some(root_sprite),
        sprite_expressions,
    })
}

fn merge_expressions(
    configured: Option<Vec<ExpressionOption>>,
    discovered: &[String],
) -> Vec<ExpressionOption> {
    let mut map: BTreeMap<String, ExpressionOption> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();

    let base_list = configured.unwrap_or_else(default_expressions);
    for mut item in base_list {
        item.id = item.id.trim().to_lowercase();
        if item.id.is_empty() {
            continue;
        }
        if item.shortcut.is_none() {
            item.shortcut = default_shortcut_for(&item.id);
        }
        if !map.contains_key(&item.id) {
            order.push(item.id.clone());
        }
        map.insert(item.id.clone(), item);
    }

    for id in discovered {
        if !map.contains_key(id) {
            order.push(id.clone());
            map.insert(
                id.clone(),
                ExpressionOption {
                    id: id.clone(),
                    label: id.clone(),
                    shortcut: default_shortcut_for(id),
                },
            );
        }
    }

    order.into_iter().filter_map(|id| map.remove(&id)).collect()
}

fn default_shortcut_for(id: &str) -> Option<String> {
    match id {
        "neutral" => Some("Ctrl+Shift+1".to_string()),
        "happy" => Some("Ctrl+Shift+2".to_string()),
        "surprised" => Some("Ctrl+Shift+3".to_string()),
        "angry" => Some("Ctrl+Shift+4".to_string()),
        _ => None,
    }
}

fn find_image(dir: &Path, stem: &str, url_prefix: &str, rel_prefix: &str) -> Option<String> {
    for ext in IMAGE_EXTENSIONS {
        let file_name = format!("{stem}.{ext}");
        let candidate = dir.join(&file_name);
        if candidate.is_file() {
            return Some(format!("{url_prefix}/{rel_prefix}{file_name}"));
        }
    }
    None
}

fn scan_layered_parts(dir: &Path, url_prefix: &str, rel_prefix: &str) -> LayeredParts {
    LayeredParts {
        back_hair: find_image(dir, "back_hair", url_prefix, rel_prefix),
        base: find_image(dir, "base", url_prefix, rel_prefix),
        eyes_open: find_image(dir, "eyes_open", url_prefix, rel_prefix),
        pupils: find_image(dir, "pupils", url_prefix, rel_prefix),
        eye_mask: find_image(dir, "eye_mask", url_prefix, rel_prefix),
        eyes_blink: find_image(dir, "eyes_blink", url_prefix, rel_prefix),
        mouth_closed: find_image(dir, "mouth_closed", url_prefix, rel_prefix),
        mouth_half: find_image(dir, "mouth_half", url_prefix, rel_prefix),
        mouth_open: find_image(dir, "mouth_open", url_prefix, rel_prefix),
        front_hair: find_image(dir, "front_hair", url_prefix, rel_prefix),
    }
}

fn scan_sprite_parts(
    dir: &Path,
    url_prefix: &str,
    rel_prefix: &str,
    name_prefix: &str,
) -> SpriteParts {
    SpriteParts {
        idle: find_image(dir, &format!("{name_prefix}idle"), url_prefix, rel_prefix),
        talk: find_image(dir, &format!("{name_prefix}talk"), url_prefix, rel_prefix),
        idle_blink: find_image(
            dir,
            &format!("{name_prefix}idle_blink"),
            url_prefix,
            rel_prefix,
        ),
        talk_blink: find_image(
            dir,
            &format!("{name_prefix}talk_blink"),
            url_prefix,
            rel_prefix,
        ),
    }
}

pub fn resolve_safe_asset_path(
    avatars_dir: &Path,
    avatar_id: &str,
    rel_path: &str,
) -> Option<PathBuf> {
    if avatar_id.is_empty()
        || avatar_id.contains('/')
        || avatar_id.contains('\\')
        || avatar_id == "."
        || avatar_id == ".."
    {
        return None;
    }

    let mut clean = PathBuf::new();
    for component in Path::new(rel_path).components() {
        match component {
            Component::Normal(part) => clean.push(part),
            _ => return None,
        }
    }
    if clean.as_os_str().is_empty() {
        return None;
    }

    let full = avatars_dir.join(avatar_id).join(clean);
    if full.is_file() {
        Some(full)
    } else {
        None
    }
}

pub fn content_type_for(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .as_deref()
    {
        Some("png") | Some("apng") => "image/png",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("gif") => "image/gif",
        Some("json") => "application/json",
        _ => "application/octet-stream",
    }
}

pub fn export_template(avatars_dir: &Path, kind: &str) -> Result<String, String> {
    fs::create_dir_all(avatars_dir).map_err(|e| e.to_string())?;

    match kind {
        "sprite" => export_sprite_template(avatars_dir),
        _ => export_layered_template(avatars_dir),
    }
}

fn export_layered_template(avatars_dir: &Path) -> Result<String, String> {
    let id = "sample-layered";
    let dir = avatars_dir.join(id);
    let happy_dir = dir.join("expr_happy");
    fs::create_dir_all(&happy_dir).map_err(|e| e.to_string())?;

    let base_svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 320">
  <ellipse cx="160" cy="176" rx="110" ry="114" fill="#1e293b" />
  <ellipse cx="160" cy="170" rx="96" ry="100" fill="#fde6d2" stroke="#1e293b" stroke-width="5" />
  <path d="M64 148 Q74 66 160 64 Q246 66 256 148 Q226 116 198 132 Q182 98 160 122 Q138 98 122 132 Q94 116 64 148 Z" fill="#4f46e5" stroke="#1e293b" stroke-width="4" stroke-linejoin="round" />
  <ellipse cx="104" cy="194" rx="15" ry="8" fill="#fb7185" opacity="0.45" />
  <ellipse cx="216" cy="194" rx="15" ry="8" fill="#fb7185" opacity="0.45" />
</svg>"##;

    let eyes_open_svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 320">
  <ellipse cx="118" cy="166" rx="18" ry="20" fill="#ffffff" stroke="#1e293b" stroke-width="4" />
  <ellipse cx="202" cy="166" rx="18" ry="20" fill="#ffffff" stroke="#1e293b" stroke-width="4" />
</svg>"##;

    let pupils_svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 320">
  <circle cx="118" cy="166" r="10" fill="#1e293b" />
  <circle cx="114" cy="161" r="3.5" fill="#ffffff" />
  <circle cx="202" cy="166" r="10" fill="#1e293b" />
  <circle cx="198" cy="161" r="3.5" fill="#ffffff" />
</svg>"##;

    let eye_mask_svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 320">
  <ellipse cx="118" cy="166" rx="16" ry="18" fill="#000000" />
  <ellipse cx="202" cy="166" rx="16" ry="18" fill="#000000" />
</svg>"##;

    let eyes_blink_svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 320">
  <path d="M104 168 Q118 176 132 168" fill="none" stroke="#1e293b" stroke-width="5" stroke-linecap="round" />
  <path d="M188 168 Q202 176 216 168" fill="none" stroke="#1e293b" stroke-width="5" stroke-linecap="round" />
</svg>"##;

    let mouth_closed_svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 320">
  <path d="M140 214 Q160 220 180 214" fill="none" stroke="#1e293b" stroke-width="5" stroke-linecap="round" />
</svg>"##;

    let mouth_half_svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 320">
  <ellipse cx="160" cy="218" rx="16" ry="9" fill="#9f1239" stroke="#1e293b" stroke-width="4" />
</svg>"##;

    let mouth_open_svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 320">
  <path d="M136 210 Q160 208 184 210 Q180 242 160 242 Q140 242 136 210 Z" fill="#9f1239" stroke="#1e293b" stroke-width="5" stroke-linejoin="round" />
  <ellipse cx="160" cy="233" rx="13" ry="6" fill="#fb7185" />
</svg>"##;

    let happy_eyes_svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 320">
  <path d="M102 172 Q118 150 134 172" fill="none" stroke="#1e293b" stroke-width="6" stroke-linecap="round" />
  <path d="M186 172 Q202 150 218 172" fill="none" stroke="#1e293b" stroke-width="6" stroke-linecap="round" />
</svg>"##;

    let happy_mouth_svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 320">
  <path d="M138 212 Q160 228 182 212" fill="none" stroke="#1e293b" stroke-width="5" stroke-linecap="round" />
</svg>"##;

    let avatar_json = r#"{
  "name": "サンプル (パーツ重ね合わせ)",
  "mode": "layered",
  "animation": {
    "idleBob": true,
    "idleBobAmplitude": 2.5,
    "talkBounce": 6.0
  },
  "tracking": {
    "tiltDeg": 6.0,
    "backHair": { "x": -4, "y": -2 },
    "base": { "x": 4, "y": 2.5 },
    "eyes": { "x": 7, "y": 4.5 },
    "pupils": { "x": 13, "y": 8 },
    "mouth": { "x": 6, "y": 4 },
    "frontHair": { "x": 6.5, "y": 3.5 }
  },
  "offsets": {
    "base": { "x": 0, "y": 0 },
    "eyes": { "x": 0, "y": 0 },
    "pupils": { "x": 0, "y": 0 },
    "mouth": { "x": 0, "y": 0 }
  }
}
"#;

    let readme = "VoxPuppet パーツ重ね合わせテンプレート\n\n\
各ファイル（PNG / WebP / SVG / GIF / APNG 対応）を同じキャンバスサイズで差し替えてください。\n\
- back_hair.png : 後ろ髪（任意・視線追従時に逆方向へ視差移動）\n\
- base.png : 顔・体のベース\n\
- eyes_open.png / eyes_blink.png : 目（白目・まばたき）\n\
- pupils.png : 黒目・瞳（任意・配置するとマウス視線に大きく追従）\n\
- eye_mask.png : 白目マスク（任意・pupils が白目からはみ出ないようクリッピング）\n\
- mouth_closed.png / mouth_half.png / mouth_open.png : 口（閉じ・半開き・全開）\n\
- front_hair.png : 前髪（任意・最前面レイヤー）\n\
- expr_<表情ID>/ : 表情ごとに上書きしたいパーツのみ配置\n\
- avatar.json : 名前・揺れ・パララックス移動量・オフセット・独自表情の設定（任意）\n";

    fs::write(dir.join("base.svg"), base_svg).map_err(|e| e.to_string())?;
    fs::write(dir.join("eyes_open.svg"), eyes_open_svg).map_err(|e| e.to_string())?;
    fs::write(dir.join("pupils.svg"), pupils_svg).map_err(|e| e.to_string())?;
    fs::write(dir.join("eye_mask.svg"), eye_mask_svg).map_err(|e| e.to_string())?;
    fs::write(dir.join("eyes_blink.svg"), eyes_blink_svg).map_err(|e| e.to_string())?;
    fs::write(dir.join("mouth_closed.svg"), mouth_closed_svg).map_err(|e| e.to_string())?;
    fs::write(dir.join("mouth_half.svg"), mouth_half_svg).map_err(|e| e.to_string())?;
    fs::write(dir.join("mouth_open.svg"), mouth_open_svg).map_err(|e| e.to_string())?;
    fs::write(happy_dir.join("eyes_open.svg"), happy_eyes_svg).map_err(|e| e.to_string())?;
    fs::write(happy_dir.join("mouth_closed.svg"), happy_mouth_svg).map_err(|e| e.to_string())?;
    fs::write(dir.join("avatar.json"), avatar_json).map_err(|e| e.to_string())?;
    fs::write(dir.join("README.txt"), readme).map_err(|e| e.to_string())?;

    Ok(id.to_string())
}

fn export_sprite_template(avatars_dir: &Path) -> Result<String, String> {
    let id = "sample-sprite";
    let dir = avatars_dir.join(id);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    let frame = |eyes: &str, mouth: &str| {
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 320">
  <rect x="64" y="72" width="192" height="192" rx="48" fill="#0f766e" stroke="#134e4a" stroke-width="6" />
  <rect x="82" y="92" width="156" height="152" rx="34" fill="#ccfbf1" />
  {eyes}
  {mouth}
</svg>"##
        )
    };

    let eyes_open = r##"<circle cx="126" cy="154" r="12" fill="#134e4a" /><circle cx="194" cy="154" r="12" fill="#134e4a" />"##;
    let eyes_blink = r##"<path d="M112 156 Q126 164 140 156" fill="none" stroke="#134e4a" stroke-width="5" stroke-linecap="round" /><path d="M180 156 Q194 164 208 156" fill="none" stroke="#134e4a" stroke-width="5" stroke-linecap="round" />"##;
    let mouth_closed = r##"<path d="M142 200 Q160 208 178 200" fill="none" stroke="#134e4a" stroke-width="5" stroke-linecap="round" />"##;
    let mouth_open = r##"<ellipse cx="160" cy="204" rx="18" ry="14" fill="#be123c" stroke="#134e4a" stroke-width="5" />"##;

    let avatar_json = r#"{
  "name": "サンプル (1枚絵スワップ)",
  "mode": "sprite",
  "animation": {
    "idleBob": true,
    "idleBobAmplitude": 2.0,
    "talkBounce": 7.0
  }
}
"#;

    let readme = "VoxPuppet 1枚絵スワップ（PNGTuber風）テンプレート\n\n\
状態ごとの完成絵を配置するだけで動作します（PNG / WebP / SVG / GIF / APNG 対応）。\n\
- idle.png : 待機（口閉じ・目開き）\n\
- talk.png : 発話（口開き・目開き）\n\
- idle_blink.png : 待機まばたき（任意）\n\
- talk_blink.png : 発話まばたき（任意）\n\
- expr_<表情ID>/idle.png など : 表情ごとの差分（任意）\n";

    fs::write(dir.join("idle.svg"), frame(eyes_open, mouth_closed)).map_err(|e| e.to_string())?;
    fs::write(dir.join("talk.svg"), frame(eyes_open, mouth_open)).map_err(|e| e.to_string())?;
    fs::write(dir.join("idle_blink.svg"), frame(eyes_blink, mouth_closed))
        .map_err(|e| e.to_string())?;
    fs::write(dir.join("talk_blink.svg"), frame(eyes_blink, mouth_open))
        .map_err(|e| e.to_string())?;
    fs::write(dir.join("avatar.json"), avatar_json).map_err(|e| e.to_string())?;
    fs::write(dir.join("README.txt"), readme).map_err(|e| e.to_string())?;

    Ok(id.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_avatars_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("voxpuppet_test_{label}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn scans_layered_and_sprite_templates_correctly() {
        let root = temp_avatars_dir("scan");
        export_template(&root, "layered").unwrap();
        export_template(&root, "sprite").unwrap();

        let catalog = scan_avatars(&root, 1);
        assert_eq!(catalog.avatars.len(), 4);
        assert_eq!(catalog.avatars[0].id, DEFAULT_AVATAR_ID);
        assert_eq!(catalog.avatars[1].id, BUILTIN_AVATAR_ID);

        let layered = catalog
            .avatars
            .iter()
            .find(|a| a.id == "sample-layered")
            .expect("layered avatar");
        assert_eq!(layered.mode, AvatarMode::Layered);
        assert!(layered.layered.as_ref().unwrap().base.is_some());
        assert!(layered.layered_expressions.contains_key("happy"));

        let sprite = catalog
            .avatars
            .iter()
            .find(|a| a.id == "sample-sprite")
            .expect("sprite avatar");
        assert_eq!(sprite.mode, AvatarMode::Sprite);
        assert!(sprite.sprite.as_ref().unwrap().idle.is_some());
        assert!(sprite.sprite.as_ref().unwrap().talk.is_some());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_path_traversal_in_asset_resolution() {
        let root = temp_avatars_dir("safe");
        export_template(&root, "layered").unwrap();
        assert!(resolve_safe_asset_path(&root, "sample-layered", "base.svg").is_some());
        assert!(resolve_safe_asset_path(&root, "sample-layered", "../secret.txt").is_none());
        assert!(resolve_safe_asset_path(&root, "..", "base.svg").is_none());
        let _ = fs::remove_dir_all(&root);
    }
}

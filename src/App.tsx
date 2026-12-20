import { useCallback, useEffect, useMemo, useState } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { AvatarRenderer } from "./components/AvatarRenderer";
import { useMicLipSync } from "./hooks/useMicLipSync";
import {
  BUILTIN_AVATAR_ID,
  DEFAULT_AVATAR_ID,
  DEFAULT_EXPRESSIONS,
  type AvatarCatalog,
  type AvatarManifest,
  type AvatarMode,
  type AvatarState,
  type OverlayStatus,
  type ServerInfo,
} from "./types/avatar";
import "./App.css";

const DEFAULT_SERVER_INFO: ServerInfo = {
  port: 14200,
  baseUrl: "http://localhost:14200",
  overlayUrl: "http://localhost:14200/overlay",
  wsUrl: "ws://localhost:14200/ws",
};

const DEFAULT_CATALOG: AvatarCatalog = {
  avatarsDir: "",
  revision: 1,
  avatars: [
    {
      id: DEFAULT_AVATAR_ID,
      name: "デフォルト アニメアバター",
      mode: "layered",
      animation: { idleBob: true, idleBobAmplitude: 2.0, talkBounce: 4.5 },
      offsets: {},
      tracking: {
        tiltDeg: 1.2,
        backHair: { x: -2, y: -1 },
        base: { x: 1.5, y: 1 },
        eyes: { x: 1.5, y: 1 },
        pupils: { x: 12.5, y: 7 },
        mouth: { x: 1.5, y: 1 },
        frontHair: { x: 2.5, y: 1.5 },
      },
      expressions: DEFAULT_EXPRESSIONS,
      layered: {
        base: "/builtin-avatar/base.webp",
        pupils: "/builtin-avatar/pupils.webp",
        eyeMask: "/builtin-avatar/eye_mask.webp",
        eyesBlink: "/builtin-avatar/eyes_blink.webp",
        mouthOpen: "/builtin-avatar/mouth_open.webp",
      },
      layeredExpressions: {
        happy: {
          base: "/builtin-avatar/expr_happy.webp",
          mouthOpen: "/builtin-avatar/mouth_open.webp",
        },
        surprised: {
          base: "/builtin-avatar/expr_surprised.webp",
          mouthOpen: "/builtin-avatar/mouth_open.webp",
        },
        angry: {
          base: "/builtin-avatar/expr_angry.webp",
          mouthOpen: "/builtin-avatar/mouth_open.webp",
        },
      },
    },
    {
      id: BUILTIN_AVATAR_ID,
      name: "シンプル SVG アバター",
      mode: "builtin",
      animation: { idleBob: true, idleBobAmplitude: 2.5, talkBounce: 5 },
      offsets: {
        base: { x: 0, y: 0 },
        eyes: { x: 0, y: 0 },
        mouth: { x: 0, y: 0 },
      },
      expressions: DEFAULT_EXPRESSIONS,
    },
  ],
};

function isOverlayMode(): boolean {
  const params = new URLSearchParams(window.location.search);
  return params.get("mode") === "overlay";
}

function modeLabel(mode: AvatarMode): string {
  switch (mode) {
    case "layered":
      return "パーツ重ね合わせ";
    case "sprite":
      return "1枚絵スワップ";
    default:
      return "内蔵SVG";
  }
}

export default function App() {
  const overlayMode = useMemo(() => isOverlayMode(), []);
  const runningInTauri = useMemo(() => isTauri(), []);

  const [avatarState, setAvatarState] = useState<AvatarState>({
    mouthOpen: 0,
    expression: "neutral",
    avatarId: DEFAULT_AVATAR_ID,
    avatarRevision: 1,
    lookX: 0,
    lookY: 0,
    trackingEnabled: true,
    trackingIntensity: 1.0,
    updatedAt: 0,
  });
  const [catalog, setCatalog] = useState<AvatarCatalog>(DEFAULT_CATALOG);
  const [serverInfo, setServerInfo] = useState<ServerInfo>(DEFAULT_SERVER_INFO);
  const [overlayStatus, setOverlayStatus] = useState<OverlayStatus>({
    open: false,
    clickThrough: false,
  });
  const [threshold, setThreshold] = useState(0.25);
  const [sensitivity, setSensitivity] = useState(1.8);
  const [copied, setCopied] = useState(false);
  const [avatarNotice, setAvatarNotice] = useState<string | null>(null);

  useEffect(() => {
    if (overlayMode) {
      document.documentElement.classList.add("overlay-mode");
      document.body.classList.add("overlay-mode");
    } else {
      document.documentElement.classList.remove("overlay-mode");
      document.body.classList.remove("overlay-mode");
    }
  }, [overlayMode]);

  useEffect(() => {
    if (!runningInTauri) {
      return;
    }

    void invoke<ServerInfo>("get_server_info")
      .then(setServerInfo)
      .catch(() => {});

    void invoke<AvatarState>("get_avatar_state")
      .then(setAvatarState)
      .catch(() => {});

    void invoke<AvatarCatalog>("list_avatars")
      .then(setCatalog)
      .catch(() => {});

    void invoke<OverlayStatus>("get_overlay_status")
      .then(setOverlayStatus)
      .catch(() => {});

    let unlistenState: (() => void) | undefined;
    let unlistenAvatars: (() => void) | undefined;

    void listen<AvatarState>("avatar-state-changed", (event) => {
      setAvatarState(event.payload);
    }).then((fn) => {
      unlistenState = fn;
    });

    void listen<AvatarCatalog>("avatars-updated", (event) => {
      setCatalog(event.payload);
    }).then((fn) => {
      unlistenAvatars = fn;
    });

    return () => {
      unlistenState?.();
      unlistenAvatars?.();
    };
  }, [runningInTauri]);

  const activeManifest: AvatarManifest | null = useMemo(
    () => catalog.avatars.find((a) => a.id === avatarState.avatarId) ?? catalog.avatars[0] ?? null,
    [avatarState.avatarId, catalog.avatars],
  );

  const availableExpressions = useMemo(
    () =>
      activeManifest && activeManifest.expressions.length > 0
        ? activeManifest.expressions
        : DEFAULT_EXPRESSIONS,
    [activeManifest],
  );

  const sendMouthOpen = useCallback(
    (mouthOpen: number) => {
      const clamped = Math.max(0, Math.min(1, mouthOpen));
      setAvatarState((prev) => ({ ...prev, mouthOpen: clamped }));
      if (runningInTauri) {
        void invoke("update_mouth", { mouthOpen: clamped }).catch(() => {});
      }
    },
    [runningInTauri],
  );

  const handleExpressionChange = useCallback(
    (expression: string) => {
      setAvatarState((prev) => ({ ...prev, expression }));
      if (runningInTauri) {
        void invoke("set_expression", { expression }).catch(() => {});
      }
    },
    [runningInTauri],
  );

  const handleTrackingConfigChange = useCallback(
    (enabled: boolean, intensity: number) => {
      setAvatarState((prev) => ({
        ...prev,
        trackingEnabled: enabled,
        trackingIntensity: intensity,
        ...(enabled ? {} : { lookX: 0, lookY: 0 }),
      }));
      if (runningInTauri) {
        void invoke("set_tracking_config", { enabled, intensity }).catch(() => {});
      }
    },
    [runningInTauri],
  );

  const handleSelectAvatar = useCallback(
    async (avatarId: string) => {
      setAvatarState((prev) => ({ ...prev, avatarId }));
      if (!runningInTauri) return;
      try {
        const updated = await invoke<AvatarState>("select_avatar", { avatarId });
        setAvatarState(updated);
      } catch (err) {
        setAvatarNotice(`アバター切替に失敗しました: ${String(err)}`);
      }
    },
    [runningInTauri],
  );

  const handleReloadAvatars = useCallback(async () => {
    if (!runningInTauri) return;
    try {
      const updated = await invoke<AvatarCatalog>("reload_avatars");
      setCatalog(updated);
      setAvatarNotice("アバター一覧を再読み込みしました。");
      window.setTimeout(() => setAvatarNotice(null), 2500);
    } catch (err) {
      setAvatarNotice(`再読み込みに失敗しました: ${String(err)}`);
    }
  }, [runningInTauri]);

  const handleOpenAvatarsFolder = useCallback(async () => {
    if (!runningInTauri) return;
    try {
      await invoke("open_avatars_folder");
    } catch (err) {
      setAvatarNotice(`フォルダを開けませんでした: ${String(err)}`);
    }
  }, [runningInTauri]);

  const handleExportTemplate = useCallback(
    async (kind: "layered" | "sprite") => {
      if (!runningInTauri) return;
      try {
        const updated = await invoke<AvatarCatalog>("export_avatar_template", { kind });
        setCatalog(updated);
        setAvatarNotice(
          kind === "layered"
            ? "パーツ重ね合わせテンプレート（sample-layered）を書き出しました。"
            : "1枚絵スワップテンプレート（sample-sprite）を書き出しました。",
        );
        window.setTimeout(() => setAvatarNotice(null), 3500);
      } catch (err) {
        setAvatarNotice(`テンプレート作成に失敗しました: ${String(err)}`);
      }
    },
    [runningInTauri],
  );

  const mic = useMicLipSync({
    threshold,
    sensitivity,
    onMouthChange: sendMouthOpen,
  });

  const handleCopyUrl = useCallback(async () => {
    try {
      await navigator.clipboard.writeText(serverInfo.overlayUrl);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      // Fallback: select input text manually
    }
  }, [serverInfo.overlayUrl]);

  const handleToggleOverlay = useCallback(async () => {
    if (!runningInTauri) return;
    try {
      const status = await invoke<OverlayStatus>("toggle_overlay_window");
      setOverlayStatus(status);
    } catch (err) {
      console.error("Failed to toggle overlay window:", err);
    }
  }, [runningInTauri]);

  const handleToggleClickThrough = useCallback(async () => {
    if (!runningInTauri || !overlayStatus.open) return;
    try {
      const next = !overlayStatus.clickThrough;
      const status = await invoke<OverlayStatus>("set_overlay_click_through", {
        ignore: next,
      });
      setOverlayStatus(status);
    } catch (err) {
      console.error("Failed to toggle click-through:", err);
    }
  }, [overlayStatus.clickThrough, overlayStatus.open, runningInTauri]);

  if (overlayMode) {
    return (
      <div className="overlay-viewport" data-tauri-drag-region>
        <AvatarRenderer
          manifest={activeManifest}
          serverBaseUrl={serverInfo.baseUrl}
          revision={Math.max(catalog.revision, avatarState.avatarRevision)}
          mouthOpen={avatarState.mouthOpen}
          expression={avatarState.expression}
          lookX={avatarState.lookX}
          lookY={avatarState.lookY}
          trackingEnabled={avatarState.trackingEnabled}
          trackingIntensity={avatarState.trackingIntensity}
          className="overlay-avatar"
        />
      </div>
    );
  }

  const currentExpressionMeta =
    availableExpressions.find((e) => e.id === avatarState.expression) ?? {
      id: avatarState.expression,
      label: avatarState.expression,
    };

  return (
    <div className="app-shell">
      <header className="app-header">
        <div>
          <h1 className="app-title">VoxPuppet</h1>
          <p className="app-subtitle">音声リップシンク &amp; ホットキー配信アバター</p>
        </div>
        <div className="status-pills">
          <span className="pill pill-accent">表情: {currentExpressionMeta.label}</span>
          <span className={`pill ${mic.isRunning ? "pill-live" : "pill-muted"}`}>
            {mic.isRunning ? "マイクON" : "マイク停止中"}
          </span>
        </div>
      </header>

      <main className="main-grid">
        <section className="card preview-card">
          <div className="card-header">
            <h2>アバタープレビュー</h2>
            <span className="mono-badge">
              口: {Math.round(avatarState.mouthOpen * 100)}%
            </span>
          </div>

          <div className="avatar-stage">
            <AvatarRenderer
              manifest={activeManifest}
              serverBaseUrl={serverInfo.baseUrl}
              revision={Math.max(catalog.revision, avatarState.avatarRevision)}
              mouthOpen={avatarState.mouthOpen}
              expression={avatarState.expression}
              lookX={avatarState.lookX}
              lookY={avatarState.lookY}
              trackingEnabled={avatarState.trackingEnabled}
              trackingIntensity={avatarState.trackingIntensity}
              className="preview-avatar"
            />
          </div>

          <div className="manual-test">
            <div className="field-row">
              <label htmlFor="manual-mouth">手動リップシンクテスト</label>
              <span className="value-label">
                {avatarState.mouthOpen.toFixed(2)}
              </span>
            </div>
            <input
              id="manual-mouth"
              type="range"
              min={0}
              max={1}
              step={0.01}
              value={avatarState.mouthOpen}
              disabled={mic.isRunning}
              onChange={(e) => sendMouthOpen(Number(e.target.value))}
            />
            {mic.isRunning && (
              <p className="hint-text">マイク入力中は自動で口の開き具合が更新されます。</p>
            )}
          </div>
        </section>

        <div className="controls-column">
          <section className="card">
            <div className="card-header">
              <h2>アバター選択 &amp; データ差し替え</h2>
              {activeManifest && (
                <span className="mono-badge">{modeLabel(activeManifest.mode)}</span>
              )}
            </div>

            <div className="field-group">
              <label htmlFor="avatar-select" className="field-label">
                使用するアバター
              </label>
              <select
                id="avatar-select"
                className="select-input"
                value={avatarState.avatarId}
                onChange={(e) => void handleSelectAvatar(e.target.value)}
              >
                {catalog.avatars.map((av) => (
                  <option key={av.id} value={av.id}>
                    {av.name} ({modeLabel(av.mode)})
                  </option>
                ))}
              </select>
            </div>

            <div className="action-row">
              <button
                type="button"
                className="btn btn-secondary"
                disabled={!runningInTauri}
                onClick={() => void handleOpenAvatarsFolder()}
              >
                フォルダを開く
              </button>
              <button
                type="button"
                className="btn btn-secondary"
                disabled={!runningInTauri}
                onClick={() => void handleReloadAvatars()}
              >
                再読み込み
              </button>
              <button
                type="button"
                className="btn btn-secondary"
                disabled={!runningInTauri}
                onClick={() => void handleExportTemplate("layered")}
              >
                テンプレート (パーツ)
              </button>
              <button
                type="button"
                className="btn btn-secondary"
                disabled={!runningInTauri}
                onClick={() => void handleExportTemplate("sprite")}
              >
                テンプレート (1枚絵)
              </button>
            </div>

            {catalog.avatarsDir && (
              <p className="path-box" title={catalog.avatarsDir}>
                保存先: {catalog.avatarsDir}
              </p>
            )}
            <p className="hint-text">
              フォルダ内に画像を保存・更新すると自動リロードされ、OBS側にも即時反映されます（PNG / WebP / SVG / GIF / APNG、任意の avatar.json 対応）。
            </p>
            {avatarNotice && <p className="notice-text">{avatarNotice}</p>}
          </section>

          <section className="card">
            <div className="card-header">
              <h2>OBS ブラウザソース連携</h2>
              <span className="mono-badge">Port {serverInfo.port}</span>
            </div>
            <p className="card-desc">
              OBS Studio の「ブラウザ」ソースに以下のURLを設定すると、透過背景でアバターを表示できます。
            </p>
            <div className="url-copy-row">
              <input
                type="text"
                readOnly
                value={serverInfo.overlayUrl}
                className="url-input"
                onFocus={(e) => e.currentTarget.select()}
              />
              <button type="button" className="btn btn-primary" onClick={handleCopyUrl}>
                {copied ? "コピー済" : "コピー"}
              </button>
            </div>
          </section>

          <section className="card">
            <div className="card-header">
              <h2>マイク &amp; リップシンク</h2>
              <button
                type="button"
                className={`btn ${mic.isRunning ? "btn-danger" : "btn-primary"}`}
                onClick={() => (mic.isRunning ? mic.stop() : void mic.start())}
              >
                {mic.isRunning ? "マイク停止" : "マイク開始"}
              </button>
            </div>

            <div className="field-group">
              <div className="field-row">
                <label htmlFor="mic-select">入力デバイス</label>
                <button
                  type="button"
                  className="btn-link"
                  onClick={() => void mic.refreshDevices()}
                >
                  再取得
                </button>
              </div>
              <select
                id="mic-select"
                className="select-input"
                value={mic.selectedDeviceId}
                onChange={(e) => {
                  const nextId = e.target.value;
                  mic.setSelectedDeviceId(nextId);
                  if (mic.isRunning) {
                    void mic.start(nextId);
                  }
                }}
              >
                {mic.devices.length === 0 ? (
                  <option value="">デフォルトマイク</option>
                ) : (
                  mic.devices.map((device) => (
                    <option key={device.deviceId} value={device.deviceId}>
                      {device.label}
                    </option>
                  ))
                )}
              </select>
            </div>

            <div className="field-group">
              <div className="field-row">
                <span>現在のマイク音量 (dBFS)</span>
                <span className="value-label">
                  {Math.round(mic.volume * 100)}% ({mic.volumeDb.toFixed(0)} dB)
                </span>
              </div>
              <div className="meter-track" aria-label="マイク音量メーター">
                <div
                  className={`meter-fill ${mic.volume > threshold ? "meter-active" : ""}`}
                  style={{ width: `${Math.min(100, mic.volume * 100)}%` }}
                />
                <div
                  className="meter-threshold"
                  style={{ left: `${Math.min(100, threshold * 100)}%` }}
                  title={`しきい値: ${Math.round(threshold * 100)}%`}
                />
              </div>
            </div>

            <div className="sliders-grid">
              <div className="field-group">
                <div className="field-row">
                  <label htmlFor="threshold-slider">しきい値 (ノイズゲート)</label>
                  <span className="value-label">{Math.round(threshold * 100)}%</span>
                </div>
                <input
                  id="threshold-slider"
                  type="range"
                  min={0.02}
                  max={0.85}
                  step={0.01}
                  value={threshold}
                  onChange={(e) => setThreshold(Number(e.target.value))}
                />
              </div>

              <div className="field-group">
                <div className="field-row">
                  <label htmlFor="sensitivity-slider">感度 (ゲイン)</label>
                  <span className="value-label">{sensitivity.toFixed(1)}x</span>
                </div>
                <input
                  id="sensitivity-slider"
                  type="range"
                  min={0.5}
                  max={6}
                  step={0.1}
                  value={sensitivity}
                  onChange={(e) => setSensitivity(Number(e.target.value))}
                />
              </div>
            </div>

            {mic.error && <p className="error-text">{mic.error}</p>}
          </section>

          <section className="card">
            <div className="card-header">
              <h2>マウス視線追従</h2>
              <button
                type="button"
                className={`btn ${avatarState.trackingEnabled ? "btn-primary" : "btn-secondary"}`}
                onClick={() =>
                  handleTrackingConfigChange(
                    !avatarState.trackingEnabled,
                    avatarState.trackingIntensity,
                  )
                }
              >
                {avatarState.trackingEnabled ? "視線追従: ON" : "視線追従: OFF"}
              </button>
            </div>
            <div className="field-group">
              <div className="field-row">
                <label htmlFor="tracking-intensity">追従の強さ（視差・2.5D傾き）</label>
                <span className="value-label">
                  {avatarState.trackingIntensity.toFixed(1)}x / X:{avatarState.lookX.toFixed(2)} Y:
                  {avatarState.lookY.toFixed(2)}
                </span>
              </div>
              <input
                id="tracking-intensity"
                type="range"
                min={0}
                max={2}
                step={0.1}
                disabled={!avatarState.trackingEnabled}
                value={avatarState.trackingIntensity}
                onChange={(e) =>
                  handleTrackingConfigChange(avatarState.trackingEnabled, Number(e.target.value))
                }
              />
            </div>
            <p className="hint-text">
              別アプリ操作中もマウスカーソル方向へ視線・パーツが追従します。パーツ重ね合わせ時に
              pupils / eye_mask / back_hair / front_hair を置くと立体感が増します。
            </p>
          </section>

          <section className="card">
            <div className="card-header">
              <h2>表情切替 &amp; グローバルショートカット</h2>
            </div>
            <div className="expression-grid">
              {availableExpressions.map((item) => {
                const active = avatarState.expression === item.id;
                return (
                  <button
                    key={item.id}
                    type="button"
                    className={`expression-btn ${active ? "active" : ""}`}
                    onClick={() => handleExpressionChange(item.id)}
                  >
                    <span className="expression-name">{item.label}</span>
                    {item.shortcut && <kbd className="shortcut-kbd">{item.shortcut}</kbd>}
                  </button>
                );
              })}
            </div>
          </section>

          <section className="card">
            <div className="card-header">
              <h2>デスクトップ透過オーバーレイ</h2>
            </div>
            <div className="overlay-actions">
              <button
                type="button"
                className="btn btn-secondary"
                disabled={!runningInTauri}
                onClick={handleToggleOverlay}
              >
                {overlayStatus.open ? "透過オーバーレイを閉じる" : "透過オーバーレイを開く"}
              </button>
              <button
                type="button"
                className={`btn ${overlayStatus.clickThrough ? "btn-primary" : "btn-secondary"}`}
                disabled={!runningInTauri || !overlayStatus.open}
                onClick={handleToggleClickThrough}
              >
                クリックスルー: {overlayStatus.clickThrough ? "ON" : "OFF"}
              </button>
            </div>
            <p className="hint-text">
              透過ウィンドウは枠なし・最前面で表示され、クリックスルーOFF時はドラッグで移動できます。
            </p>
          </section>
        </div>
      </main>
    </div>
  );
}

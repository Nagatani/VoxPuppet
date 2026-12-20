import { useCallback, useEffect, useMemo, useState } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { DummyAvatar } from "./components/DummyAvatar";
import { useMicLipSync } from "./hooks/useMicLipSync";
import {
  EXPRESSIONS,
  type AvatarState,
  type ExpressionId,
  type OverlayStatus,
  type ServerInfo,
} from "./types/avatar";
import "./App.css";

const DEFAULT_SERVER_INFO: ServerInfo = {
  port: 14200,
  overlayUrl: "http://localhost:14200/overlay",
  wsUrl: "ws://localhost:14200/ws",
};

function isOverlayMode(): boolean {
  const params = new URLSearchParams(window.location.search);
  return params.get("mode") === "overlay";
}

export default function App() {
  const overlayMode = useMemo(() => isOverlayMode(), []);
  const runningInTauri = useMemo(() => isTauri(), []);

  const [avatarState, setAvatarState] = useState<AvatarState>({
    mouthOpen: 0,
    expression: "neutral",
    updatedAt: 0,
  });
  const [serverInfo, setServerInfo] = useState<ServerInfo>(DEFAULT_SERVER_INFO);
  const [overlayStatus, setOverlayStatus] = useState<OverlayStatus>({
    open: false,
    clickThrough: false,
  });
  const [threshold, setThreshold] = useState(0.08);
  const [sensitivity, setSensitivity] = useState(2.2);
  const [copied, setCopied] = useState(false);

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

    void invoke<OverlayStatus>("get_overlay_status")
      .then(setOverlayStatus)
      .catch(() => {});

    let unlisten: (() => void) | undefined;
    void listen<AvatarState>("avatar-state-changed", (event) => {
      setAvatarState(event.payload);
    }).then((fn) => {
      unlisten = fn;
    });

    return () => {
      unlisten?.();
    };
  }, [runningInTauri]);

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
    (expression: ExpressionId) => {
      setAvatarState((prev) => ({ ...prev, expression }));
      if (runningInTauri) {
        void invoke("set_expression", { expression }).catch(() => {});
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
        <DummyAvatar
          mouthOpen={avatarState.mouthOpen}
          expression={avatarState.expression}
          className="overlay-avatar"
        />
      </div>
    );
  }

  const currentExpressionMeta =
    EXPRESSIONS.find((e) => e.id === avatarState.expression) ?? EXPRESSIONS[0];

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
            <DummyAvatar
              mouthOpen={avatarState.mouthOpen}
              expression={avatarState.expression}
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
                <span>現在のマイク音量 (RMS)</span>
                <span className="value-label">{Math.round(mic.volume * 100)}%</span>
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
                  min={0.01}
                  max={0.5}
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
                  max={5}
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
              <h2>表情切替 &amp; グローバルショートカット</h2>
            </div>
            <div className="expression-grid">
              {EXPRESSIONS.map((item) => {
                const active = avatarState.expression === item.id;
                return (
                  <button
                    key={item.id}
                    type="button"
                    className={`expression-btn ${active ? "active" : ""}`}
                    onClick={() => handleExpressionChange(item.id)}
                  >
                    <span className="expression-name">{item.label}</span>
                    <kbd className="shortcut-kbd">{item.shortcut}</kbd>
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

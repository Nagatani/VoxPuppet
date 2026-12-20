# VoxPuppet

音声によるリップシンクとグローバルショートカットで操作できる、OBS Studio 連携対応の Live2D / PNGTuber 風アバター配信ツールです（Tauri v2 + Rust `axum` + React + TypeScript）。

## 主な機能
- **音声リップシンク**: Web Audio API によるマイク入力・RMS音量解析（しきい値・感度調整、音量メーター付き）
- **グローバルショートカット**: 別アプリ操作中でも `Ctrl+Shift+1`〜`4` で表情切替（通常 / 笑顔 / 驚き / 怒り）
- **OBS ブラウザソース連携**: 内蔵 `axum` HTTP/WebSocket サーバー（`http://localhost:14200/overlay`）で完全透過アバターをリアルタイム同期
- **デスクトップ透過オーバーレイ**: 枠なし・最前面表示・クリックスルー切替に対応
- **アバター差し替え & ホットリロード**:
  - **パーツ重ね合わせ方式（`layered`）** と **1枚絵スワップ方式（`sprite`）** の両対応（ファイル名で自動判定）
  - PNG / WebP / SVG / GIF / APNG、任意の `avatar.json`（揺れ・オフセット・カスタム表情）に対応
  - フォルダ内の画像更新を自動検知してアプリ・OBS 双方へ即時反映

## 開発・起動方法

```bash
npm install
npm run tauri dev
```

OBS Studio で「ソース追加 → ブラウザ」を作成し、URL に `http://localhost:14200/overlay` を設定してください。

## アバター画像の作成ガイド
生成AIで自作アバター画像を作るためのプロンプト集・手順は以下を参照してください。
- [docs/avatar-ai-prompts.md](docs/avatar-ai-prompts.md)

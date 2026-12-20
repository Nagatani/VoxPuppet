# VoxPuppet

音声によるリップシンク・グローバルショートカット・マウス視線追従に対応した、OBS Studio 連携 Live2D / PNGTuber 風アバター配信ツールです（Tauri v2 + Rust `axum` + React + TypeScript）。

## 主な機能
- **音声リップシンク**: Web Audio API（dBFS 対数メーター）によるマイク入力・しきい値＆感度調整
- **マウス視線追従**: 別アプリ操作中もグローバルカーソル位置を取得し、まぶたマスク（`eye_mask`）の内側で瞳（`pupils`）が滑らかに追従
- **グローバルショートカット**: 別アプリ操作中でも `Ctrl+Shift+1`〜`4` で表情切替（通常 / 笑顔 / 驚き / 怒り）
- **OBS ブラウザソース連携**: 内蔵 `axum` HTTP/WebSocket サーバー（`http://localhost:14200/overlay`）で完全透過アバターをリアルタイム同期
- **デスクトップ透過オーバーレイ**: 枠なし・最前面表示・クリックスルー切替に対応
- **アバター差し替え & ホットリロード**:
  - **パーツ重ね合わせ方式（`layered`）** と **1枚絵スワップ方式（`sprite`）** の両対応（ファイル名で自動判定）
  - PNG / WebP / SVG / GIF / APNG、任意の `avatar.json`（揺れ・視線追従量・オフセット・カスタム表情）に対応
  - フォルダ内の画像更新を自動検知してアプリ・OBS 双方へ即時反映

## 開発・起動方法

```bash
npm install
npm run tauri dev
```

OBS Studio で「ソース追加 → ブラウザ」を作成し、URL に `http://localhost:14200/overlay` を設定してください。

## 自作アバターの作成ガイド（生成AIプロンプト & 自動抽出ツール）
デフォルトアバターと同じ「瞳追従付き・リアル寄りアニメアバター」を生成AIで作るためのプロンプト集・手順、および自動パーツ抽出スクリプト（`scripts/build-layered-avatar.py`）の使い方は以下を参照してください。
- [docs/avatar-ai-prompts.md](docs/avatar-ai-prompts.md)

# 生成AI向けアバター画像作成プロンプト集

VoxPuppet で使える自作アバター画像を、画像生成AI（Gemini / ChatGPT / Midjourney 等）で作成するためのプロンプト集です。

> **おすすめの方式:** 画像生成AIで作る場合は、位置ズレが起きにくい **「1枚絵スワップ方式（`sprite`）」** が最も安定します。まず基準となる `idle.png` を1枚生成し、その画像を添付して「構図固定で目と口だけ編集」する手順を推奨します。

---

## 1. 1枚絵スワップ方式（`sprite`・おすすめ）

### Step 1: 基準画像（`idle.png`）を生成する

#### 日本語プロンプト
```text
配信用VTuber・PNGTuber風のアバターイラスト。胸から上のバストアップ、正面を向いている。
キャラクター設定：[特徴を記入：例「黒髪ボブ、青い目、紺色のパーカーとヘッドホンをつけた落ち着いた雰囲気の女性」]
表情：穏やかな通常顔、目は開いていて、口は閉じている。
スタイル：現代的なアニメ調のセル塗り、くっきりした主線、フラットで視認性の高い配色。
構図：正方形（1:1）の中央に配置、頭や肩が端で見切れないよう余白を残す。
背景：切り抜きやすい均一な単色グリーン（#00FF00）、背景に影やグラデーションを入れない。
注意：キャラクターの服・髪・目には緑色を使わないこと。文字・ロゴ・透かしは入れない。
```

#### 英語プロンプト（高精度向け）
```text
PNGTuber / VTuber streaming avatar illustration, chest-up bust portrait facing front, centered in a 1:1 square canvas with generous margin around the head and shoulders.
Character: [e.g., calm young woman with short dark bob hair, blue eyes, wearing a navy hoodie and studio headphones].
Expression: neutral gentle expression, eyes open, mouth closed.
Art style: clean modern anime cel-shading, crisp dark lineart, vibrant clear colors.
Background: solid flat chroma-key green (#00FF00), no shadows, no gradients, no text or watermarks. Do not use green on the character's clothes, hair, or eyes.
```

---

### Step 2: 差分画像を生成する（`idle.png` を添付して編集指示）

Step 1 で生成した `idle.png` をチャットに添付し、**1枚ずつ**以下のプロンプトで差分を生成します。

#### `talk.png`（口開き・発話中）
```text
添付画像のキャラクターの「口」だけを「あ」と元気に開いた形に変更してください。
輪郭、髪、服、目、ポーズ、画風、カメラ位置、単色グリーン背景は1ピクセルも動かさず完全に維持してください。
```

#### `idle_blink.png`（まばたき・口閉じ）
```text
添付画像のキャラクターの「両目」だけを自然に閉じた（まばたき）状態に変更してください。
口は閉じたまま、その他の要素・位置・画風・背景は完全に維持してください。
```

#### `talk_blink.png`（まばたき・口開き）
```text
添付画像のキャラクターの「両目」を自然に閉じ、「口」を「あ」と開いた状態に変更してください。
その他の要素・位置・画風・背景は完全に維持してください。
```

#### 表情差分（`expr_happy/`, `expr_surprised/`, `expr_angry/`）
- **笑顔（`expr_happy/idle.png`）**
  ```text
  添付画像のキャラクターの表情を「満面の笑顔（目が弧を描く笑い目、口角の上がった微笑み、頬に少し赤み）」に変更してください。
  頭の位置、髪型、服、画風、背景は完全に維持してください。
  ```
- **驚き（`expr_surprised/idle.png`）**
  ```text
  添付画像のキャラクターの表情を「驚いて目を大きく見開き、眉が上がり、口を小さく『お』の形に開いた顔」に変更してください。
  頭の位置、髪型、服、画風、背景は完全に維持してください。
  ```
- **怒り（`expr_angry/idle.png`）**
  ```text
  添付画像のキャラクターの表情を「眉をひそめて少し頬を膨らませた怒り顔（口は閉じている）」に変更してください。
  頭の位置、髪型、服、画風、背景は完全に維持してください。
  ```

※ 各表情の `talk.png` も欲しい場合は、それぞれの `idle.png` を添付して「口だけ開いた形に変更」と指示します。

---

## 2. パーツ重ね合わせ方式（`layered`）で作る場合

生成AIだけで透過パーツの位置を完全一致させるのは難しいため、**「目・口を取り除いたベース画像（`base.png`）」** を生成し、目・口パーツはペイントソフトで切り抜くか別レイヤーとして用意すると綺麗に仕上がります。

#### `base.png`（目・口なしベース：`idle.png` を添付して指示）
```text
添付画像のキャラクターから「目・眉・口」だけを自然に取り除き、肌色で滑らかに馴染ませてください。
輪郭、髪、頬のチーク、服、ポーズ、位置、背景は完全に維持してください。
```

配置するファイル名（すべて同じキャンバスサイズの透過画像）：
- `base.png`
- `eyes_open.png` / `eyes_blink.png`
- `mouth_closed.png` / `mouth_half.png` / `mouth_open.png`
- `expr_happy/eyes_open.png` など（上書きしたいパーツのみ配置）

---

## 3. テイスト別アレンジ例（Step 1 の「スタイル」差し替え用）

- **ちびキャラ（デフォルメ）**
  > `2頭身のちびキャラ（SD）イラスト、太めで丸みのある主線、ポップで可愛らしいパステルカラー。`
- **動物・マスコット系**
  > `配信マスコット風の柴犬キャラクター（ヘッドホン着用）、デフォルメされた親しみやすいカートゥーン調、くっきりした輪郭線。`
- **サイバー・ロボット系**
  > `モニター顔のかわいい小型ロボットアバター、丸みのある白いボディ、画面内にドット風の目と口が表示されるデザイン。`
- **ドット絵（ピクセルアート）**
  > `レトロゲーム風のくっきりしたピクセルアート（ドット絵）アバター、アンチエイリアスなし、少ない色数で視認性が高いデザイン。`

---

## 4. 生成後の仕上げ & VoxPuppet への配置手順

1. **背景透過**: 単色グリーン（`#00FF00`）背景を透過ツール（remove.bg、Photoshop、CLIP STUDIO、Python `rembg` など）で抜き、透過 PNG で保存します。
2. **サイズ統一**: 全ファイルを同じ正方形解像度（例: `512x512` または `1024x1024`）に揃えます。
3. **フォルダへ配置**:
   - VoxPuppet の **「フォルダを開く」** ボタンから `avatars/` フォルダを開きます。
   - 新しいサブフォルダ（例: `avatars/my-avatar/`）を作成し、画像を配置します。
   - ファイルを保存すると **自動リロード** され、ドロップダウンからすぐ選択できるようになります（OBS ブラウザソース側にも即時反映）。

### 任意の `avatar.json` サンプル
フォルダ内に `avatar.json` を置くと、表示名・揺れ具合・独自表情をカスタマイズできます。

```json
{
  "name": "マイアバター",
  "mode": "sprite",
  "animation": {
    "idleBob": true,
    "idleBobAmplitude": 2.5,
    "talkBounce": 6.0
  },
  "expressions": [
    { "id": "neutral", "label": "通常" },
    { "id": "happy", "label": "笑顔" },
    { "id": "surprised", "label": "驚き" },
    { "id": "angry", "label": "怒り" }
  ]
}
```

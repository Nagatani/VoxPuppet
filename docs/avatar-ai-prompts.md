# VoxPuppet 生成AIアバター作成マニュアル

VoxPuppet のデフォルトアバターと同じ **「リアル寄りの現代アニメ調＋マウス視線追従（瞳のみ独立移動・まぶたクリッピング）」** アバターを、画像生成AI（Gemini / ChatGPT などの画像編集対応モデル）で自作するための完全マニュアルです。

---

## 方式の選び方

| 方式 | 必要なAI生成枚数 | 瞳の視線追従 | おすすめ用途 |
| :--- | :--- | :---: | :--- |
| **方式A: 瞳追従付きレイヤー方式（`layered`・おすすめ）** | 最小 2枚（推奨 4〜7枚） | **◎ まぶた内で瞳が追従** | デフォルトと同じリアル寄りアニメ・Live2D風に見せたい場合 |
| **方式B: 1枚絵スワップ方式（`sprite`）** | 最小 2枚（推奨 4〜7枚） | △ 全体の微細傾きのみ | 最小手数で動かしたい・SDキャラやマスコット向け |

---

## 方式A：瞳追従付きリアル寄りアニメアバターの作り方（おすすめ）

### 全体の流れ
1. 生成AIで **基準画像（`idle`）** を1枚作る
2. `idle` をチャットに添付し、**白目ベース（`sclera`）**・**口開き（`talk`）**・**まばたき（`blink`）**・**表情差分** を1枚ずつ編集生成する
3. 同梱スクリプト `scripts/build-layered-avatar.py` を1回実行して、透過・瞳抽出・白目マスク・`avatar.json` を一括生成する（手動切り抜きも可）

---

### Step 1：基準画像（`idle.jpg`）を生成する

#### 日本語プロンプト
```text
配信用VTuberアバターの正面バストアップイラスト（胸から上、1:1の正方形）。
頭や肩が画像の端で見切れないよう、周囲に十分な余白を取って中央に配置する。

キャラクター設定：
- [ここに特徴を記入：例「黒紺のレイヤーが入ったミディアムヘア、深い青色の瞳、落ち着いた雰囲気の若い大人」]
- リアル寄りの現代アニメ調の顔立ち（精緻で艶のある瞳、自然な鼻と唇、肌や髪の繊細な陰影、デフォルメしすぎない等身）
- 服装：[例「チャコールグレーと濃紺のテックウェア風パーカー（シルバーのアクセント）、首にスタジオ用ヘッドホンを掛けている」]

表情：穏やかな通常顔。両目は開いて正面を向き、口は自然に閉じている。
ライティング：清潔感のあるスタジオ照明＋繊細なリムライト、高品質な現代アニメキービジュアル風。
背景：切り抜き用の完全に均一な単色ブライトグリーン（#00FF00）。グラデーション、影、小物、文字、透かしは一切入れない。
重要：髪・瞳・肌・服・ヘッドホンなど、キャラクター本体には緑色を一切使わないこと。
```

#### 英語プロンプト（より安定した品質向け）
```text
Generate a single 1:1 square chest-up bust portrait of a semi-realistic modern anime-style VTuber / streamer avatar facing directly front, centered with generous margin around the head and shoulders so nothing is cropped at the edges.

Character design:
- [Describe character: e.g., Young adult character with refined, slightly realistic anime facial proportions, detailed glossy deep-blue eyes, natural subtle nose and lips, soft realistic shading on skin and hair, not chibi.]
- [Describe hair: e.g., Stylish layered dark navy-black medium hair with soft highlights and natural strands.]
- [Describe outfit: e.g., Wearing a sleek charcoal-gray and indigo casual techwear hoodie/jacket with subtle silver accents and modern over-ear studio headphones resting around the neck.]
- Expression: calm, gentle neutral expression, eyes open looking straight ahead, mouth softly closed.
- Lighting: soft clean studio key light with delicate rim light, rich semi-realistic anime illustration quality.
- Background: completely uniform solid flat chroma-key bright green (#00FF00) with zero gradients, zero shadows, zero props, zero text, zero watermarks.
- IMPORTANT: Do NOT use any green color anywhere on the character's hair, eyes, skin, clothes, or accessories.
```

---

### Step 2：白目ベース画像（`sclera.jpg`）を生成する【瞳追従のキモ】

Step 1 で作った **`idle.jpg` を必ず添付** し、以下のプロンプトで瞳（黒目）だけを取り除きます。

#### 日本語プロンプト
```text
添付画像の両目の「内側」だけを編集してください。
瞳（虹彩・黒目）と目のハイライトを完全に取り除き、開いた目の内側全体を滑らかな白い白目（上まつ毛直下にうっすらとした自然なグレーの影のみ）で塗りつぶしてください。
上下のまつ毛、まぶた、眉、肌、髪、鼻、閉じた口、服、構図、照明、単色グリーン背景（#00FF00）は1ピクセルも変えず完全に維持してください。
```

#### 英語プロンプト
```text
Edit the reference image.
Change ONLY the interior of both open eyes: completely remove the irises, black pupils, and eye highlights, filling the entire inside of both eyes with clean, smooth soft white sclera (with only the gentle subtle gray shadow right under the upper eyelashes).
Keep the dark upper and lower eyelashes, eyelids, eyebrows, skin, hair strands, nose, closed mouth, outfit, lighting, framing, and the exact solid flat #00FF00 green background 100% pixel-identical.
```

> **チェックポイント:** `idle.jpg` と `sclera.jpg` を並べて、まつ毛・輪郭・髪の位置がズレていないことを確認してください。ズレていなければ、次の自動抽出で瞳とハイライトが綺麗に抜けます。

---

### Step 3：口開き・まばたき・表情差分を生成する（すべて `idle.jpg` を添付）

必要な分だけ **`idle.jpg` を添付** して1枚ずつ生成します。

- **`talk.jpg`（口開き・発話中）**
  ```text
  添付画像の「口」だけを、自然に「あ」と発話して開いた形（淡いピンクの口内と自然な上の歯が少し見える程度）に変更してください。
  それ以外（開いた目、眉、髪、輪郭、服、構図、照明、単色グリーン背景 #00FF00）は1ピクセルも動かさず完全に維持してください。
  ```
- **`blink.jpg`（まばたき・口閉じ）**
  ```text
  添付画像の「両目」だけを、リラックスして自然に閉じた（まばたき）状態（下向きに緩やかにカーブするまつ毛ライン）に変更してください。
  口は閉じたまま、それ以外の要素・位置・構図・単色グリーン背景（#00FF00）は100%完全に維持してください。
  ```
- **`expr_happy.jpg`（笑顔差分・任意）**
  ```text
  添付画像の「表情」だけを温かい笑顔（上向きに弧を描く笑い目、少し上がった柔らかい眉、明るい微笑み、頬にうっすらとしたチーク）に変更してください。
  髪型、輪郭、服、構図、照明、単色グリーン背景（#00FF00）は完全に維持してください。
  ```
- **`expr_surprised.jpg`（驚き差分・任意）**
  ```text
  添付画像の「表情」だけを驚き顔（少し大きく見開いた目とやや小さめの瞳、上がった眉、小さく丸く「お」の形に開いた口）に変更してください。
  髪型、輪郭、服、構図、照明、単色グリーン背景（#00FF00）は完全に維持してください。
  ```
- **`expr_angry.jpg`（怒り差分・任意）**
  ```text
  添付画像の「表情」だけを不機嫌・怒り顔（中央に向かって鋭く寄せた眉、少し細めた強い眼差し、引き結んだ不満げな口）に変更してください。
  髪型、輪郭、服、構図、照明、単色グリーン背景（#00FF00）は完全に維持してください。
  ```

---

### Step 4：パーツ抽出＆VoxPuppet への配置

#### 方法A：同梱スクリプトで自動生成する（おすすめ・1コマンド）

生成した画像を1つのフォルダ（例：`~/Desktop/raw-avatar/`）に以下のファイル名で保存します：
```text
raw-avatar/
├── idle.jpg            # 必須（基準画像）
├── sclera.jpg          # 必須（白目ベース）
├── talk.jpg            # 任意（口開き）
├── blink.jpg           # 任意（まばたき）
├── expr_happy.jpg      # 任意（笑顔）
├── expr_surprised.jpg  # 任意（驚き）
└── expr_angry.jpg      # 任意（怒り）
```

ターミナルで VoxPuppet リポジトリ直下から以下を実行します（前提：`ffmpeg` がインストール済み。`cwebp` があれば軽量 WebP、無ければ PNG を出力します）：

```bash
python3 scripts/build-layered-avatar.py \
  ~/Desktop/raw-avatar \
  "$HOME/Library/Application Support/com.voxpuppet.app/avatars/my-avatar" \
  --name "マイアニメアバター"
```

実行すると以下が自動生成され、起動中の VoxPuppet と OBS に **自動リロードで即時反映** されます：
- `base.webp`（透過済み・白目ベース）
- `pupils.webp`（ハイライトを保持した瞳パーツ）
- `eye_mask.webp`（まぶた形状ぴったりのクリッピングマスク）
- `eyes_blink.webp`（まばたき上書きパーツ）
- `mouth_open.webp`（口開き上書きパーツ）
- `expr_*.webp`（表情差分）
- `avatar.json`（板っぽい傾きを抑え、瞳追従を主役にした初期設定）

#### 方法B：Photoshop / CLIP STUDIO 等で手動作成する場合

同じ正方形キャンバスサイズ（例: `640×640` または `1024×1024`）の透過 PNG / WebP で以下を用意し、VoxPuppet の **「フォルダを開く」** から `avatars/<任意の名前>/` に配置します。

| ファイル名 | 役割 | 必須 |
| :--- | :--- | :---: |
| `base.png` | 白目状態の顔・体ベース | 必須 |
| `pupils.png` | 瞳（黒目・虹彩・ハイライト）のみの透過画像 | 推奨（視線追従用） |
| `eye_mask.png` | 白目の領域だけを黒（不透明）で塗ったマスク画像 | 推奨（はみ出し防止） |
| `eyes_blink.png` | 閉じた目（まぶた）のみの透過画像 | 任意 |
| `mouth_open.png` | 開いた口のみの透過画像（`mouth_half.png` で3段階も可） | 任意 |
| `back_hair.png` / `front_hair.png` | 後ろ髪・前髪を別レイヤーにしたい場合 | 任意 |
| `expr_happy.png` 等 | 表情切替用の差分画像（または `expr_happy/` フォルダ） | 任意 |

---

### Step 5：`avatar.json` による自然な動きの調整

「板のように画像全体が傾く違和感」を防ぎ、**瞳の動きを主役にする**ための推奨設定です（スクリプト実行時は自動生成されます）：

```json
{
  "name": "マイアニメアバター",
  "mode": "layered",
  "animation": {
    "idleBob": true,
    "idleBobAmplitude": 2.0,
    "talkBounce": 4.5
  },
  "tracking": {
    "tiltDeg": 1.2,
    "backHair": { "x": -2.0, "y": -1.0 },
    "base": { "x": 1.5, "y": 1.0 },
    "eyes": { "x": 1.5, "y": 1.0 },
    "pupils": { "x": 12.5, "y": 7.0 },
    "mouth": { "x": 1.5, "y": 1.0 },
    "frontHair": { "x": 2.5, "y": 1.5 }
  }
}
```

- **`tiltDeg`**: 画像全体の3D傾き角度。リアル寄りイラストでは `0〜1.5` 程度が最も自然です（完全に傾きを消したい場合は `0`）。
- **`base` / `eyes` / `mouth`**: 同じ値（例: `x: 1.5, y: 1.0`）に揃えると、口やまぶたのパーツ境界が一切ズレません。
- **`pupils`**: `eyes` との差分が瞳の実際の移動量になります（上記例では左右 `±11px`、上下 `±6px`）。目が小さいキャラは `x: 8, y: 5` などに下げると自然です。

---

## 方式B：かんたん1枚絵スワップ方式（`sprite`）

瞳の個別追従は不要で、もっと手軽に動かしたい場合は `sclera.jpg` を作らずに、背景透過した `idle.png` / `talk.png` / `idle_blink.png` / `talk_blink.png` をフォルダに置くだけで動作します。
1枚絵方式で傾きの違和感を減らすには、`avatar.json` で `"tiltDeg": 0` または `1.0` に設定するのがおすすめです。

---

## トラブルシューティング

- **髪の端に緑のフチが残る**: スクリプトの `--similarity 0.26 --blend 0.10` のように数値を少し上げて再実行してみてください。
- **「Could not auto-detect two eyes」と出る**: `idle.jpg` と `sclera.jpg` の間で目の位置がズレているか、白目がグレーすぎる可能性があります。Step 2 のプロンプトで「白目をはっきり白く、他の位置は固定」と再生成してください。
- **口開き時にあごや鼻の輪郭が少しにじむ**: `talk.jpg` で口以外（あごの輪郭など）が動いてしまった場合に起きます。`talk.jpg` を再生成するか、`mouth_open.webp` の不要部分を消しゴムで消してください。

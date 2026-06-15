# skk-cratemoji

Unicode CLDR の絵文字名を使って SKK 辞書を生成する Rust スクリプト

キー名は Unicode 標準の名称をスネークケースに変換したものです（例: `grinning_face`、`thumbs_up`）。

## 必要なもの

- Rust（nightly）

```bash
rustup install nightly
```

## インストール

### macSKK

```bash
./generate_jisyo.rs 2>/dev/null \
  > ~/Library/Containers/net.mtgto.inputmethod.macSKK/Data/Documents/Dictionaries/SKK-JISYO.emoji.utf8
```

macSKK の設定を開き、「辞書」タブから `SKK-JISYO.emoji.utf8` を追加して有効にします。

### AquaSKK

```bash
./generate_jisyo.rs 2>/dev/null \
  > ~/Library/Application\ Support/AquaSKK/SKK-JISYO.emoji.utf8
```

AquaSKK の環境設定の「辞書」タブを開き、「SKK 辞書(UTF-8)」として追加します。

### 辞書ファイルを直接ダウンロード

Rust 環境がなくても、生成済みの辞書ファイルを直接ダウンロードできます。

```bash
curl -O https://raw.githubusercontent.com/torabit/skk-cratemoji/main/SKK-JISYO.emoji.utf8
```

## 使い方

▽モードで絵文字の Unicode 名を入力します。キー名は [Unicode CLDR](https://cldr.unicode.org/) の英語短縮名をスネークケースに変換したものです。

| 入力 | 変換結果 |
|------|---------|
| `grinning_face` | 😀 |
| `grinning_face_with_big_eyes` | 😃 |
| `sparkling_heart` | 💖 |
| `thumbs_up` | 👍 |

## 辞書の更新

`emojis` クレートが新しい Unicode バージョンに対応したら、スクリプトを再実行するだけで辞書が更新されます。

```bash
./generate_jisyo.rs 2>/dev/null > SKK-JISYO.emoji.utf8
```

## ライセンス

MIT

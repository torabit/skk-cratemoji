# skk-cratemoji

Unicode CLDR の絵文字名を使って SKK 辞書を生成する Rust スクリプト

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

▽モードで絵文字の名前を入力します。

### 英語（デフォルト）

キー名は [Unicode CLDR](https://cldr.unicode.org/) の英語名をスネークケースに変換したものに加え、CLDR アノテーションのキーワード（`three` など）も含まれます。

| 入力 | 変換結果 |
|------|---------|
| `grinning_face` | 😀 |
| `grinning_face_with_big_eyes` | 😃 |
| `sparkling_heart` | 💖 |
| `thumbs_up` | 👍🏿 |
| `three` | 3️⃣ 👌🏿 🕒 🕞 🤟🏿 |

> [!NOTE]
> CLDR アノテーションの取得にはネットワーク接続が必要です。オフライン実行時は正式名のみで生成されます（`three` などのキーワードは含まれません）。

### 日本語（`--lang ja` で生成した場合）

CLDR の日本語アノテーションがキーに追加されます。カタカナはひらがなに変換されます。

| 入力 | 変換結果 |
|------|---------|
| `さる` | 🐒🐵🦧 |
| `うさぎ` | 🐇🐰 |
| `ねこ` | 🐈🐱 |

## 言語オプション

`--lang` で CLDR の言語別アノテーションを追加できます。

```bash
# 英語のみ（デフォルト）
./generate_jisyo.rs 2>/dev/null > SKK-JISYO.emoji.utf8

# 英語 + 日本語
./generate_jisyo.rs --lang ja 2>/dev/null > SKK-JISYO.emoji.utf8

# 英語 + 複数言語
./generate_jisyo.rs --lang ja --lang ko 2>/dev/null > SKK-JISYO.emoji.utf8
```

言語コードは [Unicode CLDR](https://github.com/unicode-org/cldr-json/tree/main/cldr-json/cldr-annotations-full/annotations) で公開されているものが使えます。

## 辞書の更新

`emojis` クレートや Unicode CLDR が更新されたら、スクリプトを再実行するだけです。

```bash
./generate_jisyo.rs --lang ja 2>/dev/null > SKK-JISYO.emoji.utf8
```

## ライセンス

MIT

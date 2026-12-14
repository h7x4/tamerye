# tamerye

tamerye is an SQLite extension for transliterating and normalizing Japanese text.
It was designed with [mugiten](https://git.pvv.ntnu.no/mugiten/mugiten) in mind, but should in theory work anywhere.

## Functions

| Function | Example |
|---|---|
| `hiragana_to_katakana(text)` | `ひらがな` → `ヒラガナ` |
| `katakana_to_hiragana(text)` | `カタカナ` → `かたかな` |
| `halfwidth_katakana_to_fullwidth_katakana(text)` | `ｶﾀｶﾅ` → `カタカナ` |
| `fullwidth_katakana_to_halfwidth_katakana(text)` | `カタカナ` → `ｶﾀｶﾅ` |
| `halfwidth_romaji_to_fullwidth_romaji(text)` | `abc` → `ａｂｃ` |
| `fullwidth_romaji_to_halfwidth_romaji(text)` | `ａｂｃ` → `abc` |
| `normalize_jp(text)` | `ｺｰﾋｰ` → `こおひい` |

`normalize_jp` in particular is useful for doing kana-independent dictionary lookup.

All functions are deterministic, so they can be used in indexes:

```sql
CREATE INDEX idx_word_normalized ON word(normalize_jp(reading));
SELECT * FROM word WHERE normalize_jp(reading) = normalize_jp('コーヒー');
```

## Building

```sh
cargo build --release
```

```
sqlite> .load ./target/release/libtamerye
```

The Nix flake also provides a static library, an SQLite build and CLI with the extension linked in, and Android
builds of the shared library (`nix flake show`).

## License

MIT

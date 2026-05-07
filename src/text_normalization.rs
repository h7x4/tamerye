use crate::kana_transliteration::{
    transliterate_halfwidth_katakana_to_fullwidth_katakana, transliterate_katakana_to_hiragana,
};

pub fn normalize_japanese_text(text: &str) -> String {
    let text = transliterate_halfwidth_katakana_to_fullwidth_katakana(text);
    transliterate_katakana_to_hiragana(&text)
}

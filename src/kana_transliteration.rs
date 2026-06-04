use crate::util::{
    replace_char_in_place, transpose_codepoints_in_range, transpose_codepoints_in_range_in_place,
};

fn hiragana_vowel_map(hiragana: char) -> Option<char> {
    match hiragana {
        'あ' | 'ぁ' => Some('あ'),
        'い' | 'ぃ' => Some('い'),
        'う' | 'ゔ' | 'ぅ' => Some('う'),
        'え' | 'ぇ' => Some('え'),
        'お' | 'ぉ' => Some('お'),
        'か' | 'が' => Some('あ'),
        'き' | 'ぎ' => Some('い'),
        'く' | 'ぐ' => Some('う'),
        'け' | 'げ' => Some('え'),
        'こ' | 'ご' => Some('お'),
        'さ' | 'ざ' => Some('あ'),
        'し' | 'じ' => Some('い'),
        'す' | 'ず' => Some('う'),
        'せ' | 'ぜ' => Some('え'),
        'そ' | 'ぞ' => Some('お'),
        'た' | 'だ' => Some('あ'),
        'ち' | 'ぢ' => Some('い'),
        'つ' | 'づ' => Some('う'),
        'て' | 'で' => Some('え'),
        'と' | 'ど' => Some('お'),
        'な' => Some('あ'),
        'に' => Some('い'),
        'ぬ' => Some('う'),
        'ね' => Some('え'),
        'の' => Some('お'),
        'は' | 'ば' | 'ぱ' => Some('あ'),
        'ひ' | 'び' | 'ぴ' => Some('い'),
        'ふ' | 'ぶ' | 'ぷ' => Some('う'),
        'へ' | 'べ' | 'ぺ' => Some('え'),
        'ほ' | 'ぼ' | 'ぽ' => Some('お'),
        'ま' => Some('あ'),
        'み' => Some('い'),
        'む' => Some('う'),
        'め' => Some('え'),
        'も' => Some('お'),
        'や' | 'ゃ' => Some('あ'),
        'ゆ' | 'ゅ' => Some('う'),
        'よ' | 'ょ' => Some('お'),
        'ら' => Some('あ'),
        'り' => Some('い'),
        'る' => Some('う'),
        'れ' => Some('え'),
        'ろ' => Some('お'),
        'わ' | 'ゎ' => Some('あ'),
        'ゐ' => Some('い'),
        'ゑ' => Some('え'),
        'を' => Some('お'),
        'ん' => Some('ん'),
        _ => None,
    }
}

fn katakana_vowel_map(katakana: char) -> Option<char> {
    match katakana {
        'ア' | 'ァ' => Some('ア'),
        'イ' | 'ィ' => Some('イ'),
        'ウ' | 'ヴ' | 'ゥ' => Some('ウ'),
        'エ' | 'ェ' => Some('エ'),
        'オ' | 'ォ' => Some('オ'),
        'カ' | 'ガ' => Some('ア'),
        'キ' | 'ギ' => Some('イ'),
        'ク' | 'グ' => Some('ウ'),
        'ケ' | 'ゲ' => Some('エ'),
        'コ' | 'ゴ' => Some('オ'),
        'サ' | 'ザ' => Some('ア'),
        'シ' | 'ジ' => Some('イ'),
        'ス' | 'ズ' => Some('ウ'),
        'セ' | 'ゼ' => Some('エ'),
        'ソ' | 'ゾ' => Some('オ'),
        'タ' | 'ダ' => Some('ア'),
        'チ' | 'ヂ' => Some('イ'),
        'ツ' | 'ヅ' => Some('ウ'),
        'テ' | 'デ' => Some('エ'),
        'ト' | 'ド' => Some('オ'),
        'ナ' => Some('ア'),
        'ニ' => Some('イ'),
        'ヌ' => Some('ウ'),
        'ネ' => Some('エ'),
        'ノ' => Some('オ'),
        'ハ' | 'バ' | 'パ' => Some('ア'),
        'ヒ' | 'ビ' | 'ピ' => Some('イ'),
        'フ' | 'ブ' | 'プ' => Some('ウ'),
        'ヘ' | 'ベ' | 'ペ' => Some('エ'),
        'ホ' | 'ボ' | 'ポ' => Some('オ'),
        'マ' => Some('ア'),
        'ミ' => Some('イ'),
        'ム' => Some('ウ'),
        'メ' => Some('エ'),
        'モ' => Some('オ'),
        'ヤ' | 'ャ' => Some('ア'),
        'ユ' | 'ュ' => Some('ウ'),
        'ヨ' | 'ョ' => Some('オ'),
        'ラ' => Some('ア'),
        'リ' => Some('イ'),
        'ル' => Some('ウ'),
        'レ' => Some('エ'),
        'ロ' => Some('オ'),
        'ワ' | 'ヮ' => Some('ア'),
        'ヰ' => Some('イ'),
        'ヱ' => Some('エ'),
        'ヲ' => Some('オ'),
        'ン' => Some('ン'),
        _ => None,
    }
}

// See charts:
// - Basic Latin: https://www.unicode.org/charts/PDF/U0000.pdf
// - Hiragana: https://www.unicode.org/charts/PDF/U3040.pdf
// - Katakana: https://www.unicode.org/charts/PDF/U30A0.pdf
// - Halfwidth and Fullwidth Forms: https://www.unicode.org/charts/PDF/UFF00.pdf

pub(crate) fn transliterate_katakana_to_hiragana_script_only_in_place(katakana: &mut String) {
    transpose_codepoints_in_range_in_place(katakana, -96, 'ァ'.into(), 'ヶ'.into());

    let mut byte_index = 0;
    let mut previous_result_char = None;

    while byte_index < katakana.len() {
        let c = katakana[byte_index..].chars().next().unwrap();
        let replacement = match c {
            'ヽ' if previous_result_char.is_some() => 'ゝ',
            'ヾ' if previous_result_char.is_some() => 'ゞ',
            _ => c,
        };

        replace_char_in_place(katakana, byte_index, c, replacement);
        previous_result_char = Some(replacement);
        byte_index += c.len_utf8();
    }
}

pub(crate) fn expand_hiragana_long_vowel_marks_in_place(text: &mut String) {
    let mut byte_index = 0;
    let mut previous_result_char = None;

    while byte_index < text.len() {
        let c = text[byte_index..].chars().next().unwrap();
        let replacement = match c {
            'ー' => previous_result_char
                .and_then(hiragana_vowel_map)
                .unwrap_or('ー'),
            _ => c,
        };

        replace_char_in_place(text, byte_index, c, replacement);
        previous_result_char = Some(replacement);
        byte_index += c.len_utf8();
    }
}

pub fn transliterate_katakana_to_hiragana(katakana: &str) -> String {
    let mut result = katakana.to_string();
    transliterate_katakana_to_hiragana_script_only_in_place(&mut result);
    expand_hiragana_long_vowel_marks_in_place(&mut result);
    result
}

pub(crate) fn transliterate_hiragana_to_katakana_in_place(hiragana: &mut String) {
    transpose_codepoints_in_range_in_place(hiragana, 96, 12353, 12438);

    let mut byte_index = 0;
    let mut previous_original_char = None;

    // Find instances of long vowels, and convert them into long vowel marks (ー).
    while byte_index < hiragana.len() {
        let c = hiragana[byte_index..].chars().next().unwrap();
        let replacement = match c {
            'ア' | 'イ' | 'ウ' | 'エ' | 'オ'
                if previous_original_char
                    .is_some_and(|prev| katakana_vowel_map(prev) == Some(c) || prev == 'ー') =>
            {
                'ー'
            }
            _ => c,
        };

        replace_char_in_place(hiragana, byte_index, c, replacement);
        previous_original_char = Some(c);
        byte_index += c.len_utf8();
    }
}

pub fn transliterate_hiragana_to_katakana(hiragana: &str) -> String {
    let mut result = hiragana.to_string();
    transliterate_hiragana_to_katakana_in_place(&mut result);
    result
}

pub fn transliterate_fullwidth_romaji_to_halfwidth_romaji(fullwidth: &str) -> String {
    transpose_codepoints_in_range(
        &transpose_codepoints_in_range(fullwidth, -65248, 0xFF01, 0xFF5E),
        -12256,
        12288,
        12288,
    )
}

pub fn transliterate_halfwidth_romaji_to_fullwidth_romaji(halfwidth: &str) -> String {
    transpose_codepoints_in_range(
        &transpose_codepoints_in_range(halfwidth, 65248, 0x21, 0x7E),
        12256,
        32,
        32,
    )
}

pub fn transliterate_halfwidth_katakana_to_fullwidth_katakana(halfwidth: &str) -> String {
    let mut result = String::with_capacity(halfwidth.len());
    let mut chars = halfwidth.chars().peekable();
    while let Some(c) = chars.next() {
        let out: &[char] = match c {
            'ｦ' => &['ヲ'],
            'ｧ' => &['ァ'],
            'ｨ' => &['ィ'],
            'ｩ' => &['ゥ'],
            'ｪ' => &['ェ'],
            'ｫ' => &['ォ'],
            'ｬ' => &['ャ'],
            'ｭ' => &['ュ'],
            'ｮ' => &['ョ'],
            'ｯ' => &['ッ'],
            'ｰ' => &['ー'],
            'ｱ' => &['ア'],
            'ｲ' => &['イ'],
            'ｳ' => &['ウ'],
            'ｴ' => &['エ'],
            'ｵ' => &['オ'],
            'ｶ' if chars.peek() == Some(&'ﾞ') => {
                chars.next();
                &['ガ']
            }
            'ｶ' => &['カ'],
            'ｷ' if chars.peek() == Some(&'ﾞ') => {
                chars.next();
                &['ギ']
            }
            'ｷ' => &['キ'],
            'ｸ' if chars.peek() == Some(&'ﾞ') => {
                chars.next();
                &['グ']
            }
            'ｸ' => &['ク'],
            'ｹ' if chars.peek() == Some(&'ﾞ') => {
                chars.next();
                &['ゲ']
            }
            'ｹ' => &['ケ'],
            'ｺ' if chars.peek() == Some(&'ﾞ') => {
                chars.next();
                &['ゴ']
            }
            'ｺ' => &['コ'],
            'ｻ' if chars.peek() == Some(&'ﾞ') => {
                chars.next();
                &['ザ']
            }
            'ｻ' => &['サ'],
            'ｼ' if chars.peek() == Some(&'ﾞ') => {
                chars.next();
                &['ジ']
            }
            'ｼ' => &['シ'],
            'ｽ' if chars.peek() == Some(&'ﾞ') => {
                chars.next();
                &['ズ']
            }
            'ｽ' => &['ス'],
            'ｾ' if chars.peek() == Some(&'ﾞ') => {
                chars.next();
                &['ゼ']
            }
            'ｾ' => &['セ'],
            'ｿ' if chars.peek() == Some(&'ﾞ') => {
                chars.next();
                &['ゾ']
            }
            'ｿ' => &['ソ'],
            'ﾀ' if chars.peek() == Some(&'ﾞ') => {
                chars.next();
                &['ダ']
            }
            'ﾀ' => &['タ'],
            'ﾁ' if chars.peek() == Some(&'ﾞ') => {
                chars.next();
                &['ヂ']
            }
            'ﾁ' => &['チ'],
            'ﾂ' if chars.peek() == Some(&'ﾞ') => {
                chars.next();
                &['ヅ']
            }
            'ﾂ' => &['ツ'],
            'ﾃ' if chars.peek() == Some(&'ﾞ') => {
                chars.next();
                &['デ']
            }
            'ﾃ' => &['テ'],
            'ﾄ' if chars.peek() == Some(&'ﾞ') => {
                chars.next();
                &['ド']
            }
            'ﾄ' => &['ト'],
            'ﾅ' => &['ナ'],
            'ﾆ' => &['ニ'],
            'ﾇ' => &['ヌ'],
            'ﾈ' => &['ネ'],
            'ﾉ' => &['ノ'],
            'ﾊ' => match chars.peek() {
                Some(&'ﾞ') => {
                    chars.next();
                    &['バ']
                }
                Some(&'ﾟ') => {
                    chars.next();
                    &['パ']
                }
                _ => &['ハ'],
            },
            'ﾋ' => match chars.peek() {
                Some(&'ﾞ') => {
                    chars.next();
                    &['ビ']
                }
                Some(&'ﾟ') => {
                    chars.next();
                    &['ピ']
                }
                _ => &['ヒ'],
            },
            'ﾌ' => match chars.peek() {
                Some(&'ﾞ') => {
                    chars.next();
                    &['ブ']
                }
                Some(&'ﾟ') => {
                    chars.next();
                    &['プ']
                }
                _ => &['フ'],
            },
            'ﾍ' => match chars.peek() {
                Some(&'ﾞ') => {
                    chars.next();
                    &['ベ']
                }
                Some(&'ﾟ') => {
                    chars.next();
                    &['ペ']
                }
                _ => &['ヘ'],
            },
            'ﾎ' => match chars.peek() {
                Some(&'ﾞ') => {
                    chars.next();
                    &['ボ']
                }
                Some(&'ﾟ') => {
                    chars.next();
                    &['ポ']
                }
                _ => &['ホ'],
            },
            'ﾏ' => &['マ'],
            'ﾐ' => &['ミ'],
            'ﾑ' => &['ム'],
            'ﾒ' => &['メ'],
            'ﾓ' => &['モ'],
            'ﾔ' => &['ヤ'],
            'ﾕ' => &['ユ'],
            'ﾖ' => &['ヨ'],
            'ﾗ' => &['ラ'],
            'ﾘ' => &['リ'],
            'ﾙ' => &['ル'],
            'ﾚ' => &['レ'],
            'ﾛ' => &['ロ'],
            'ﾜ' => &['ワ'],
            'ﾝ' => &['ン'],
            _ => &[c],
        };
        result.push_str(out.iter().collect::<String>().as_str());
    }

    result
}

pub fn transliterate_fullwidth_katakana_to_halfwidth_katakana(fullwidth: &str) -> String {
    let mut result = String::with_capacity(fullwidth.len() * 2);
    for c in fullwidth.chars() {
        let out: &[char] = match c {
            'ヲ' => &['ｦ'],
            'ァ' => &['ｧ'],
            'ィ' => &['ｨ'],
            'ゥ' => &['ｩ'],
            'ェ' => &['ｪ'],
            'ォ' => &['ｫ'],
            'ャ' => &['ｬ'],
            'ュ' => &['ｭ'],
            'ョ' => &['ｮ'],
            'ッ' => &['ｯ'],
            'ー' => &['ｰ'],
            'ア' => &['ｱ'],
            'イ' => &['ｲ'],
            'ウ' => &['ｳ'],
            'エ' => &['ｴ'],
            'オ' => &['ｵ'],
            'カ' => &['ｶ'],
            'キ' => &['ｷ'],
            'ク' => &['ｸ'],
            'ケ' => &['ｹ'],
            'コ' => &['ｺ'],
            'サ' => &['ｻ'],
            'シ' => &['ｼ'],
            'ス' => &['ｽ'],
            'セ' => &['ｾ'],
            'ソ' => &['ｿ'],
            'タ' => &['ﾀ'],
            'チ' => &['ﾁ'],
            'ツ' => &['ﾂ'],
            'テ' => &['ﾃ'],
            'ト' => &['ﾄ'],
            'ナ' => &['ﾅ'],
            'ニ' => &['ﾆ'],
            'ヌ' => &['ﾇ'],
            'ネ' => &['ﾈ'],
            'ノ' => &['ﾉ'],
            'ハ' => &['ﾊ'],
            'ヒ' => &['ﾋ'],
            'フ' => &['ﾌ'],
            'ヘ' => &['ﾍ'],
            'ホ' => &['ﾎ'],
            'マ' => &['ﾏ'],
            'ミ' => &['ﾐ'],
            'ム' => &['ﾑ'],
            'メ' => &['ﾒ'],
            'モ' => &['ﾓ'],
            'ヤ' => &['ﾔ'],
            'ユ' => &['ﾕ'],
            'ヨ' => &['ﾖ'],
            'ラ' => &['ﾗ'],
            'リ' => &['ﾘ'],
            'ル' => &['ﾙ'],
            'レ' => &['ﾚ'],
            'ロ' => &['ﾛ'],
            'ワ' => &['ﾜ'],
            'ン' => &['ﾝ'],
            'ガ' => &['ｶ', 'ﾞ'],
            'ギ' => &['ｷ', 'ﾞ'],
            'グ' => &['ｸ', 'ﾞ'],
            'ゲ' => &['ｹ', 'ﾞ'],
            'ゴ' => &['ｺ', 'ﾞ'],
            'ザ' => &['ｻ', 'ﾞ'],
            'ジ' => &['ｼ', 'ﾞ'],
            'ズ' => &['ｽ', 'ﾞ'],
            'ゼ' => &['ｾ', 'ﾞ'],
            'ゾ' => &['ｿ', 'ﾞ'],
            'ダ' => &['ﾀ', 'ﾞ'],
            'ヂ' => &['ﾁ', 'ﾞ'],
            'ヅ' => &['ﾂ', 'ﾞ'],
            'デ' => &['ﾃ', 'ﾞ'],
            'ド' => &['ﾄ', 'ﾞ'],
            'バ' => &['ﾊ', 'ﾞ'],
            'ビ' => &['ﾋ', 'ﾞ'],
            'ブ' => &['ﾌ', 'ﾞ'],
            'ベ' => &['ﾍ', 'ﾞ'],
            'ボ' => &['ﾎ', 'ﾞ'],
            'パ' => &['ﾊ', 'ﾟ'],
            'ピ' => &['ﾋ', 'ﾟ'],
            'プ' => &['ﾌ', 'ﾟ'],
            'ペ' => &['ﾍ', 'ﾟ'],
            'ポ' => &['ﾎ', 'ﾟ'],
            _ => &[c],
        };

        result.push_str(out.iter().collect::<String>().as_str());
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    // KATAKANA TO HIRAGANA

    #[test]
    fn test_katakana_to_hiragana() {
        assert_eq!(transliterate_katakana_to_hiragana("カタカナ"), "かたかな");
    }

    #[test]
    fn test_katakana_to_hiragana_with_dakuten() {
        assert_eq!(
            transliterate_katakana_to_hiragana("ガダガナピ"),
            "がだがなぴ"
        );
    }

    #[test]
    fn test_katakana_to_hiragana_with_small_tsu() {
        assert_eq!(transliterate_katakana_to_hiragana("ハッパ"), "はっぱ");
    }

    #[test]
    fn test_katakana_to_hiragana_with_small_aiueo() {
        assert_eq!(
            transliterate_katakana_to_hiragana("ハァヒィフゥヘェホォ"),
            "はぁひぃふぅへぇほぉ"
        );
    }

    #[test]
    fn test_katakana_to_hiragana_with_small_ka_ke() {
        assert_eq!(transliterate_katakana_to_hiragana("カヵヶ"), "かゕゖ");
    }

    #[test]
    fn test_katakana_to_hiragana_wi_we() {
        assert_eq!(transliterate_katakana_to_hiragana("ヰヱ"), "ゐゑ");
    }

    #[test]
    fn test_katakana_to_hiragana_long_vocal_to_dash() {
        assert_eq!(
            transliterate_katakana_to_hiragana("カタカナー"),
            "かたかなあ"
        );
    }

    #[test]
    fn test_katakana_to_hiragana_double_long_vocal_to_double_dash() {
        assert_eq!(
            transliterate_katakana_to_hiragana("カタカナーー"),
            "かたかなああ"
        );
    }

    #[test]
    fn test_katakana_to_hiragana_dont_convert_standalone_dash() {
        assert_eq!(
            transliterate_katakana_to_hiragana("ーかたかな"),
            "ーかたかな"
        );
    }

    #[test]
    fn test_katakana_to_hiragana_iteration_markers() {
        assert_eq!(transliterate_katakana_to_hiragana("コヽロ"), "こゝろ");
    }

    #[test]
    fn test_katakana_to_hiragana_iteration_markers_dakuten() {
        assert_eq!(transliterate_katakana_to_hiragana("サヾエ"), "さゞえ");
    }

    #[ignore = "FIX ME"]
    #[test]
    fn test_katakana_to_hiragana_dash_following_iteration_markers() {
        assert_eq!(transliterate_katakana_to_hiragana("サヾーエ"), "さゞあえ");
    }

    // HIRAGANA TO KATAKANA

    #[test]
    fn test_hiragana_to_katakana() {
        assert_eq!(transliterate_hiragana_to_katakana("ひらかな"), "ヒラカナ");
    }
    #[test]
    fn test_hiragana_to_katakana_with_dakuten() {
        assert_eq!(
            transliterate_hiragana_to_katakana("がだがなぴ"),
            "ガダガナピ"
        );
    }

    #[test]
    fn test_hiragana_to_katakana_with_small_tsu() {
        assert_eq!(transliterate_hiragana_to_katakana("はっぱ"), "ハッパ");
    }

    #[test]
    fn test_hiragana_to_katakana_with_small_aiueo() {
        assert_eq!(
            transliterate_hiragana_to_katakana("はぁひぃふぅへぇほぉ"),
            "ハァヒィフゥヘェホォ"
        );
    }

    #[test]
    fn test_hiragana_to_katakana_with_small_ka_ke() {
        assert_eq!(transliterate_hiragana_to_katakana("かゕゖ"), "カヵヶ");
    }

    #[test]
    fn test_hiragana_to_katakana_wi_we() {
        assert_eq!(transliterate_hiragana_to_katakana("ゐゑ"), "ヰヱ");
    }

    #[test]
    fn test_hiragana_to_katakana_dash_to_long_vocal() {
        assert_eq!(
            transliterate_hiragana_to_katakana("ひらがなあ"),
            "ヒラガナー"
        );
    }

    #[test]
    fn test_hiragana_to_katakana_double_dash_to_double_vocal() {
        assert_eq!(
            transliterate_hiragana_to_katakana("ひらがなああ"),
            "ヒラガナーー"
        );
    }

    #[test]
    fn test_hiragana_to_katakana_dont_chain_across_different_vowels() {
        assert_eq!(transliterate_hiragana_to_katakana("ああい"), "アーイ");
    }

    /// FULLWIDTH/HALFWIDTH

    #[test]
    fn test_fullwidth_romaji_to_halfwidth_romaji() {
        assert_eq!(
            transliterate_fullwidth_romaji_to_halfwidth_romaji("ＡＢＣ１２３"),
            "ABC123"
        );
    }

    #[test]
    fn test_halfwidth_romaji_to_fullwidth_romaji() {
        assert_eq!(
            transliterate_halfwidth_romaji_to_fullwidth_romaji("ABC123"),
            "ＡＢＣ１２３"
        );
    }

    #[test]
    fn test_halfwidth_katakana_to_fullwidth_katakana() {
        assert_eq!(
            transliterate_halfwidth_katakana_to_fullwidth_katakana("ｶﾀｶﾅ"),
            "カタカナ"
        );
        assert_eq!(
            transliterate_halfwidth_katakana_to_fullwidth_katakana("ｶﾞﾀﾞｶﾞﾅﾋﾟ"),
            "ガダガナピ"
        );
    }

    #[test]
    fn test_fullwidth_katakana_to_halfwidth_katakana() {
        assert_eq!(
            transliterate_fullwidth_katakana_to_halfwidth_katakana("カタカナ"),
            "ｶﾀｶﾅ"
        );
        assert_eq!(
            transliterate_fullwidth_katakana_to_halfwidth_katakana("ガダガナピ"),
            "ｶﾞﾀﾞｶﾞﾅﾋﾟ"
        );
    }
}

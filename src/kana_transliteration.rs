fn transpose_codepoints_in_range(
    text: &str,
    distance: i32,
    range_start: u32,
    range_end: u32,
) -> String {
    debug_assert!(range_start <= range_end);
    debug_assert!(i64::from(range_start) + i64::from(distance) >= 0);
    debug_assert!(i64::from(range_end) + i64::from(distance) <= i64::from(u32::MAX));

    text.chars()
        .map(|c| {
            let codepoint = c as u32;
            if range_start <= codepoint && codepoint <= range_end {
                std::char::from_u32(codepoint.strict_add_signed(distance)).unwrap_or(c)
            } else {
                c
            }
        })
        .collect()
}

// See charts:
// - Basic Latin: https://www.unicode.org/charts/PDF/U0000.pdf
// - Hiragana: https://www.unicode.org/charts/PDF/U3040.pdf
// - Katakana: https://www.unicode.org/charts/PDF/U30A0.pdf
// - Halfwidth characters: https://www.unicode.org/charts/PDF/UFF00.pdf

pub fn transliterate_katakana_to_hiragana(katakana: &str) -> String {
    transpose_codepoints_in_range(katakana, -96, 12449, 12534)
}

pub fn transliterate_hiragana_to_katakana(hiragana: &str) -> String {
    transpose_codepoints_in_range(hiragana, 96, 12353, 12438)
}

pub fn transliterate_fullwidth_romaji_to_halfwidth_romaji(halfwidth: &str) -> String {
    transpose_codepoints_in_range(
        &transpose_codepoints_in_range(halfwidth, -65248, 0xFF01, 0xFF5E),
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

    #[test]
    fn test_katakana_to_hiragana() {
        assert_eq!(transliterate_katakana_to_hiragana("カタカナ"), "かたかな");
    }

    #[test]
    fn test_hiragana_to_katakana() {
        assert_eq!(transliterate_hiragana_to_katakana("ひらがな"), "ヒラガナ");
    }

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

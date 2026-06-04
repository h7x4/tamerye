#[cfg(debug_assertions)]
fn debug_assert_transpose_codepoints_range(distance: i32, range_start: u32, range_end: u32) {
    debug_assert!(range_start <= range_end);
    debug_assert!(i64::from(range_start) + i64::from(distance) >= 0);
    debug_assert!(i64::from(range_end) + i64::from(distance) <= i64::from(u32::MAX));
}

#[cfg(debug_assertions)]
fn debug_codepoint_utf8_width(codepoint: u32) -> usize {
    std::char::from_u32(codepoint)
        .expect("transpose range endpoints must be valid Unicode scalar values")
        .len_utf8()
}

#[cfg(debug_assertions)]
fn debug_assert_transpose_codepoints_range_same_width(
    distance: i32,
    range_start: u32,
    range_end: u32,
) {
    let shifted_range_start = range_start.strict_add_signed(distance);
    let shifted_range_end = range_end.strict_add_signed(distance);

    let source_width = debug_codepoint_utf8_width(range_start);
    debug_assert_eq!(source_width, debug_codepoint_utf8_width(range_end));

    let shifted_width = debug_codepoint_utf8_width(shifted_range_start);
    debug_assert_eq!(shifted_width, debug_codepoint_utf8_width(shifted_range_end));
    debug_assert_eq!(source_width, shifted_width);
}

/// Transposes codepoints in the specified range by the specified distance.
///
/// Codepoints outside the range are left unchanged.
/// Codepoints that would be transposed to invalid Unicode scalar values are left unchanged.
///
/// This produces a new string on the heap, see [transpose_codepoints_in_range_in_place_same_width] for an in-place variant.
pub(crate) fn transpose_codepoints_in_range(
    text: &str,
    distance: i32,
    range_start: u32,
    range_end: u32,
) -> String {
    #[cfg(debug_assertions)]
    debug_assert_transpose_codepoints_range(distance, range_start, range_end);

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

#[inline]
pub(crate) fn replace_char_in_place(text: &mut String, byte_index: usize, old: char, new: char) {
    debug_assert_eq!(old.len_utf8(), new.len_utf8());

    if old == new {
        return;
    }

    let mut buffer = [0; 4];
    text.replace_range(
        byte_index..byte_index + old.len_utf8(),
        new.encode_utf8(&mut buffer),
    );
}

/// Variant of [transpose_codepoints_in_range] that modifies the input string in place.
///
/// The input and output range must consist of codepoints with the same UTF-8 width,
/// otherwise the resulting bytes will overlap with each other, or there will be gaps between them.
pub(crate) fn transpose_codepoints_in_range_in_place(
    text: &mut String,
    distance: i32,
    range_start: u32,
    range_end: u32,
) {
    #[cfg(debug_assertions)]
    debug_assert_transpose_codepoints_range(distance, range_start, range_end);
    #[cfg(debug_assertions)]
    debug_assert_transpose_codepoints_range_same_width(distance, range_start, range_end);

    let mut byte_index = 0;

    while byte_index < text.len() {
        let c = text[byte_index..].chars().next().unwrap();
        let codepoint = c as u32;
        let replacement = if range_start <= codepoint && codepoint <= range_end {
            std::char::from_u32(codepoint.strict_add_signed(distance)).unwrap_or(c)
        } else {
            c
        };

        replace_char_in_place(text, byte_index, c, replacement);

        byte_index += c.len_utf8();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transpose_codepoints_in_range_in_place_same_width() {
        let mut text = "カタカナ".to_string();
        transpose_codepoints_in_range_in_place(&mut text, -96, 'ァ'.into(), 'ヶ'.into());
        assert_eq!(text, "かたかな");
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic]
    fn test_transpose_codepoints_in_range_in_place_same_width_rejects_mixed_width_range() {
        let mut text = "A".to_string();
        transpose_codepoints_in_range_in_place(&mut text, 0, 'A'.into(), 'Ā'.into());
    }
}

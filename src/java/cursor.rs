//! Editor coordinates: 0-based lines, UTF-16 columns, the same as OpenIDEA selections.

#[cfg(test)]
use openidea_plugin::Position;

/// Byte offset of `pos`. A column past the end of the line is clamped to that
/// line. A line past the end of the file is `None`.
pub fn offset(text: &str, line: u32, character: u32) -> Option<usize> {
    let mut line_start = 0;
    for _ in 0..line {
        line_start += text[line_start..].find('\n')? + 1;
    }
    let line_end = text[line_start..]
        .find('\n')
        .map_or(text.len(), |i| line_start + i);
    let mut units = 0u32;
    for (index, ch) in text[line_start..line_end].char_indices() {
        if units >= character {
            return Some(line_start + index);
        }
        units += ch.len_utf16() as u32;
    }
    Some(line_end)
}

/// Position of byte `at`, clamped into `text`.
#[cfg(test)]
pub fn position(text: &str, at: usize) -> Position {
    let at = at.min(text.len());
    let before = &text[..at];
    let line = before.matches('\n').count() as u32;
    let line_start = before.rfind('\n').map_or(0, |index| index + 1);
    let character = text[line_start..at]
        .chars()
        .map(|ch| ch.len_utf16() as u32)
        .sum();
    Position { line, character }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_columns_round_trip_through_an_emoji() {
        let text = "ab\n😀x\nlast";
        for at in [0, 1, 2, 3, 7, 8, 9, text.len()] {
            let pos = position(text, at);
            assert_eq!(offset(text, pos.line, pos.character), Some(at), "{at}");
        }
        assert_eq!(position(text, 7), Position::new(1, 2));
        assert_eq!(offset(text, 0, 99), Some(2), "clamped to the line");
        assert_eq!(offset(text, 5, 0), None);
    }
}

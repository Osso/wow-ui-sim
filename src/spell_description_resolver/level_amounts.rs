//! The marker `$#<row><letter>` of `tools/spell_amounts.py`: an amount that depends on the level of
//! the player or of the item, or on the power of the player.

use super::Reader;
use crate::spell_amounts::AmountKey;

pub(super) struct Marker {
    pub row: u32,
    pub letter: char,
    /// Without the `$`.
    pub length: usize,
}

/// The limits of the amount of a marker.
pub(super) fn marker_limits(reader: &Reader, marker: &Marker) -> (f32, f32) {
    reader
        .amount(AmountKey::Number(marker.row), marker.letter)
        .unwrap_or_else(|| panic!("no amount with the number {}", marker.row))
}

/// `#12s`, the marker without its `$`.
pub(super) fn parse_marker(token: &str) -> Option<Marker> {
    let body = token.strip_prefix('#')?;
    let letter_place = body.find(|letter: char| !letter.is_ascii_digit())?;
    let letter = body[letter_place..].chars().next()?;
    Some(Marker {
        row: body[..letter_place].parse().ok()?,
        letter,
        length: 1 + letter_place + letter.len_utf8(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_marker_has_a_row_and_a_letter() {
        let marker = parse_marker("#12s damage").expect("marker");
        assert_eq!((marker.row, marker.letter, marker.length), (12, 's', 4));
        for text in ["s1", "z and $#3s", "{$#3s}", "/10;s1", "#s", "#12"] {
            assert!(parse_marker(text).is_none(), "{text}");
        }
    }
}

//! The marker `$#<row><letter>` of `tools/spell_amounts.py`, also with a factor (`$/10;#12s`): an
//! amount that depends on the level of the player or of the item.

use super::SimState;
use super::amount_text::limits_text;
use crate::spell_amounts::{ItemKind, Levels, amount};

struct Marker {
    factor: f32,
    row: u32,
    letter: char,
    length: usize,
}

/// `text` with its markers replaced: by the text of the amount, and in `${...}` by its number.
pub(super) fn fill_level_amounts(
    sim: &SimState,
    text: &str,
    item: Option<(u32, ItemKind)>,
) -> String {
    let levels = Levels {
        player: sim.player.level as u32,
        item,
    };
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut in_expression = false;
    while let Some(place) = rest.find(['$', '}']) {
        out.push_str(&rest[..place]);
        rest = &rest[place..];
        if let Some(marker) = parse_marker(rest) {
            out.push_str(&marker_text(sim, &marker, levels, in_expression));
            rest = &rest[marker.length..];
            continue;
        }
        in_expression = rest.starts_with("${") || (in_expression && !rest.starts_with('}'));
        out.push_str(&rest[..1]);
        rest = &rest[1..];
    }
    out.push_str(rest);
    out
}

fn marker_text(sim: &SimState, marker: &Marker, levels: Levels, in_expression: bool) -> String {
    let (low, high) = amount(marker.row, levels)
        .unwrap_or_else(|| panic!("no amount with the number {}", marker.row));
    let (low, high) = match marker.letter {
        'm' => (low, low),
        'M' => (high, high),
        _ => (low, high),
    };
    let (low, high) = (low * marker.factor, high * marker.factor);
    if in_expression {
        // VERIFIED (answers 320, 323): the average, with its sign and its fraction.
        return ((low + high) / 2.0).to_string();
    }
    limits_text(sim, marker.letter, low, high)
}

fn parse_marker(text: &str) -> Option<Marker> {
    let body = text.strip_prefix('$')?;
    let (factor, body) = match body.split_once(";#") {
        Some((factor, body)) if body_factor(factor).is_some() => (body_factor(factor)?, body),
        _ => (1.0, body.strip_prefix('#')?),
    };
    let letter_place = body.find(|letter: char| !letter.is_ascii_digit())?;
    let letter = body[letter_place..].chars().next()?;
    Some(Marker {
        factor,
        row: body[..letter_place].parse().ok()?,
        letter,
        length: text.len() - body.len() + letter_place + letter.len_utf8(),
    })
}

/// `/10` is a multiplication by a tenth in 32 bits (VERIFIED, answer 323).
fn body_factor(text: &str) -> Option<f32> {
    if let Some(divisor) = text.strip_prefix('/') {
        return divisor.parse::<f32>().ok().map(|divisor| 1.0 / divisor);
    }
    text.strip_prefix('*')?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_marker_has_a_row_a_letter_and_an_optional_factor() {
        let marker = parse_marker("$#12s damage").expect("marker");
        assert_eq!((marker.row, marker.letter, marker.length), (12, 's', 5));
        assert_eq!(marker.factor, 1.0);
        let marker = parse_marker("$/10;#7M.").expect("marker");
        assert_eq!((marker.row, marker.letter, marker.length), (7, 'M', 8));
        assert_eq!(marker.factor, 0.1);
        let marker = parse_marker("$*4;#7o").expect("marker");
        assert_eq!(marker.factor, 4.0);
        for text in ["$s1", "$z and $#3s", "${$#3s}", "$/10;s1 and $/5;#2s", "}"] {
            assert!(parse_marker(text).is_none(), "{text}");
        }
    }
}

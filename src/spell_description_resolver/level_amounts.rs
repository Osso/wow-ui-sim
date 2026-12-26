//! The marker `$#<row><letter>` of `tools/spell_amounts.py`: an amount that depends on the level of
//! the player or of the item.

use super::SimState;
use super::amount_text::limits_text;
use crate::spell_amounts::{ItemKind, Levels, amount};

struct Marker {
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
    if in_expression {
        // VERIFIED (answers 320, 323): the average, with its sign and its fraction.
        return ((low + high) / 2.0).to_string();
    }
    limits_text(sim, marker.letter, low, high)
}

fn parse_marker(text: &str) -> Option<Marker> {
    let body = text.strip_prefix("$#")?;
    let letter_place = body.find(|letter: char| !letter.is_ascii_digit())?;
    let letter = body[letter_place..].chars().next()?;
    Some(Marker {
        row: body[..letter_place].parse().ok()?,
        letter,
        length: text.len() - body.len() + letter_place + letter.len_utf8(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_marker_has_a_row_and_a_letter() {
        let marker = parse_marker("$#12s damage").expect("marker");
        assert_eq!((marker.row, marker.letter, marker.length), (12, 's', 5));
        for text in ["$s1", "$z and $#3s", "${$#3s}", "$/10;s1 and $/5;#2s", "}"] {
            assert!(parse_marker(text).is_none(), "{text}");
        }
    }
}

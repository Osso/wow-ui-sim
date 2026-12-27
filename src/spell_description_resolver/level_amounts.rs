//! The marker `$#<row><letter>` of `tools/spell_amounts.py`: an amount that depends on the level of
//! the player or of the item, or on the power of the player. The mark `$#?s12&!a5[yes][no]` of
//! `tools/spell_conditions.py`: a branch for a known spell or an aura of the player.

use super::{Reader, aura_is_active};
use crate::lua_api::globals::spellbook_data::player_knows_spell;
use crate::spell_amounts::AmountKey;

pub(super) struct Marker {
    pub row: u32,
    pub letter: char,
    /// Without the `$`.
    pub length: usize,
}

/// `text` with the branch of each marked condition. A branch can contain other conditions.
pub(super) fn select_branches(reader: &Reader, text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, marked)) = rest.split_once("$#?") {
        out.push_str(before);
        let start = marked.find('[').expect("a branch behind the condition");
        let (condition, branches) = marked.split_at(start);
        let (yes, branches) = split_branch(branches);
        let (no, behind) = split_branch(branches);
        let branch = if holds(reader, condition) { yes } else { no };
        out.push_str(&select_branches(reader, branch));
        rest = behind;
    }
    out.push_str(rest);
    out
}

/// `[a[b]c] rest` as `a[b]c` and ` rest`.
fn split_branch(text: &str) -> (&str, &str) {
    let mut depth = 0;
    let end = text
        .find(|letter: char| {
            depth += match letter {
                '[' => 1,
                ']' => -1,
                _ => 0,
            };
            depth == 0
        })
        .expect("a closed branch");
    (&text[1..end], &text[end + 1..])
}

/// `&` binds stronger than `|`.
fn holds(reader: &Reader, condition: &str) -> bool {
    condition
        .split('|')
        .any(|group| group.split('&').all(|test| test_holds(reader, test)))
}

/// `s12`: a known spell; `a12`: an active aura; `!` in front: not.
fn test_holds(reader: &Reader, test: &str) -> bool {
    if let Some(inverted) = test.strip_prefix('!') {
        return !test_holds(reader, inverted);
    }
    let (kind, id) = test.split_at(1);
    let id = id.parse().expect("the ID of a condition");
    match kind {
        "s" => player_knows_spell(reader, id),
        "a" => aura_is_active(reader, id),
        _ => panic!("no condition {test}"),
    }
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
    use crate::lua_api::state::SimState;

    #[test]
    fn a_condition_selects_a_branch_also_in_an_expression() {
        const KNOWN: u32 = 4_000_001;
        const OTHER: u32 = 4_000_002;
        let mut sim = SimState::default();
        sim.known_spells.insert(KNOWN);
        let reader = Reader::new(&sim);
        for (condition, branch) in [
            (format!("s{KNOWN}"), "yes"),
            (format!("s{OTHER}"), "no"),
            (format!("!s{KNOWN}"), "no"),
            (format!("s{KNOWN}&s{OTHER}"), "no"),
            (format!("s{OTHER}|s{KNOWN}&!s{OTHER}"), "yes"),
        ] {
            let text = format!("A $#?{condition}[yes][no] b.");
            assert_eq!(
                select_branches(&reader, &text),
                format!("A {branch} b."),
                "{condition}"
            );
        }
        let nested = format!("${{$#3m*$#?s{OTHER}[(2)][($#?s{KNOWN}[(3)][(4)])]}} x[]");
        assert_eq!(select_branches(&reader, &nested), "${$#3m*((3))} x[]");
    }

    #[test]
    fn a_marker_has_a_row_and_a_letter() {
        let marker = parse_marker("#12s damage").expect("marker");
        assert_eq!((marker.row, marker.letter, marker.length), (12, 's', 4));
        for text in ["s1", "z and $#3s", "{$#3s}", "/10;s1", "#s", "#12"] {
            assert!(parse_marker(text).is_none(), "{text}");
        }
    }
}

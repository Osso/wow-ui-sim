//! The conditions of a text (answer 365): `$?c1[x]?s12[y][z]` of the client, and `$#?s12&!a5[yes][no]`, the mark
//! of `tools/spell_conditions.py`, whose branches can contain other marks.

use super::references::closed_length;
use super::{Reader, server_amount, weapon_values};
use crate::lua_api::globals::spellbook_data::player_knows_spell;
use crate::lua_api::state::SimState;
use crate::specializations::{self, SpecInfo};
use sim_data_profile::spell_table::SpellFlag;

/// `text` with the first branch whose condition is true, or the last branch.
pub(super) fn select_branches(reader: &Reader, text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("$#?").into_iter().chain(rest.find("$?")).min() {
        out.push_str(&rest[..start]);
        let conditional = &rest[start..];
        if let Some(marked) = conditional.strip_prefix("$#?") {
            rest = select_marked(reader, marked, &mut out);
        } else {
            rest = select_raw(reader, &conditional[1..], &mut out);
        }
    }
    out.push_str(rest);
    out
}

/// Writes the branch of `s12[yes][no]` and gives the text behind it.
fn select_marked<'a>(reader: &Reader, marked: &'a str, out: &mut String) -> &'a str {
    let start = marked.find('[').expect("a branch behind the condition");
    let (condition, branches) = marked.split_at(start);
    let (yes, branches) = split_marked_branch(branches);
    let (no, behind) = split_marked_branch(branches);
    let branch = if holds(reader, condition) { yes } else { no };
    out.push_str(&select_branches(reader, branch));
    behind
}

/// `[a[b]c] rest` as `a[b]c` and ` rest`.
fn split_marked_branch(text: &str) -> (&str, &str) {
    let length = closed_length(text, '[', ']').expect("a closed branch");
    (&text[1..length - 1], &text[length..])
}

/// A condition and its text.
type Pair<'a> = (&'a str, &'a str);

/// The pairs of `?a1[x]?a2[y][z] rest`, the last text and ` rest`. VERIFIED (answer 373): the next brackets count,
/// anywhere in the text, and what is between two pairs is dropped. Only a `?` directly behind a `]` is another
/// condition. None: a pair is not there.
fn raw_pairs(text: &str) -> Option<(Vec<Pair<'_>>, &str, &str)> {
    let mut pairs = Vec::new();
    let mut rest = text;
    while let Some(conditional) = rest.strip_prefix('?') {
        let (pair, behind) = next_pair(conditional)?;
        pairs.push(pair);
        rest = behind;
    }
    let ((_, last), behind) = next_pair(rest)?;
    Some((pairs, last, behind))
}

fn next_pair(text: &str) -> Option<(Pair<'_>, &str)> {
    let (before, bracketed) = text.split_once('[')?;
    let (branch, behind) = bracketed.split_once(']')?;
    Some(((before, branch), behind))
}

/// Writes the chosen text of `?a1[x][y]` and gives the text behind it. Without all pairs only `$?` and the spaces
/// behind it go away.
fn select_raw<'a>(reader: &Reader, text: &'a str, out: &mut String) -> &'a str {
    let Some((pairs, last, behind)) = raw_pairs(text) else {
        return text[1..].trim_start_matches(' ');
    };
    let chosen = pairs.iter().find(|(condition, _)| holds(reader, condition));
    let branch = chosen.map_or(last, |(_, branch)| branch);
    out.push_str(&select_branches(reader, branch));
    behind
}

pub(super) fn holds(reader: &Reader, condition: &str) -> bool {
    let mut parser = Parser {
        reader,
        rest: condition,
    };
    parser.group()
}

struct Parser<'a> {
    reader: &'a Reader<'a>,
    rest: &'a str,
}

impl<'a> Parser<'a> {
    /// VERIFIED: `&` and `|` are equal, and each has all the rest of the group on its right side. The value is
    /// false at the start, and an unknown character changes nothing.
    fn group(&mut self) -> bool {
        let (mut value, mut is_negated) = (false, false);
        while let Some(letter) = self.rest.chars().next() {
            if letter.is_ascii_alphanumeric() {
                if let Some(found) = self.test() {
                    value = found != is_negated;
                }
                is_negated = false;
                continue;
            }
            self.rest = &self.rest[letter.len_utf8()..];
            match letter {
                '!' => is_negated = true,
                '(' => {
                    value = self.group() != is_negated;
                    is_negated = false;
                }
                ')' => break,
                '&' => return self.group() && value,
                '|' => return self.group() || value,
                _ => {}
            }
        }
        value
    }

    /// The value of one condition or comparison. None: unknown.
    fn test(&mut self) -> Option<bool> {
        let name = self.take(|letter| letter.is_ascii_alphabetic());
        let digits = self.take(|letter| letter.is_ascii_digit() || letter == '.');
        let name = name.to_ascii_lowercase();
        if name == "j" {
            return Some(self.has_mount_speed());
        }
        if matches!(name.as_str(), "" | "pl" | "w" | "owb") {
            let left = self.operand(&name, digits);
            return self.compare(left);
        }
        let operator = self.take(|letter| "<>=".contains(letter));
        if operator.is_empty() || name == "fac" {
            return state_holds(self.reader, &name, digits.parse().ok());
        }
        // VERIFIED: a comparison of another value, such as `$s1>0`, is false.
        self.take(|letter| letter.is_ascii_alphanumeric() || "$.".contains(letter));
        Some(false)
    }

    /// The letter behind `j1`. VERIFIED (answer 498): true for a speed above 0.
    fn has_mount_speed(&mut self) -> bool {
        let Some(letter) = self.rest.chars().next() else {
            return false;
        };
        self.rest = &self.rest[letter.len_utf8()..];
        self.reader.mount_speed(letter) > 0
    }

    /// None: a value without an operator, such as `15` in `diff16,15`.
    fn compare(&mut self, left: Option<f64>) -> Option<bool> {
        self.take(char::is_whitespace);
        let operator = self.take(|letter| "<>=!".contains(letter));
        if operator.is_empty() {
            return None;
        }
        self.take(|letter| letter == '$' || letter.is_whitespace());
        let sign = if self.take(|letter| letter == '-').is_empty() {
            1.0
        } else {
            -1.0
        };
        let name = self.take(|letter| letter.is_ascii_alphabetic());
        let digits = self.take(|letter| letter.is_ascii_digit() || letter == '.');
        let right = self.operand(&name.to_ascii_lowercase(), digits);
        Some(
            left.zip(right)
                .is_some_and(|(left, right)| compares(left, operator, right * sign)),
        )
    }

    /// The amounts of an aura are known only in the text of an aura.
    fn operand(&self, name: &str, digits: &str) -> Option<f64> {
        match name {
            "" => digits.parse().ok(),
            "pl" => Some(self.reader.player.level.into()),
            "w" => {
                let index = digits.parse().unwrap_or(1).max(1);
                server_amount(self.reader, self.reader.aura?.spell_id, index)
            }
            // LATER: the damage of a weapon is not known, only that there is some.
            "owb" => Some(weapon_values::weapon_value(self.reader, "owb").map_or(1.0, |v| v.0)),
            _ => None,
        }
    }

    fn take(&mut self, is_wanted: impl Fn(char) -> bool) -> &'a str {
        let end = self.rest.find(|letter| !is_wanted(letter));
        let (taken, rest) = self.rest.split_at(end.unwrap_or(self.rest.len()));
        self.rest = rest;
        taken
    }
}

fn compares(left: f64, operator: &str, right: f64) -> bool {
    match operator {
        "<" => left < right,
        "<=" => left <= right,
        ">" => left > right,
        ">=" => left >= right,
        "=" | "==" => left == right,
        "<>" | "!" | "!=" => left != right,
        _ => false,
    }
}

/// A condition on the state of the player. None: unknown to the client. LATER: the simulator has no value for the
/// last group, so each of them is false.
fn state_holds(sim: &Reader, name: &str, number: Option<u32>) -> Option<bool> {
    let is = |test: &dyn Fn(u32) -> bool| Some(number.is_some_and(test));
    match name {
        "s" => is(&|id| player_knows_spell(sim, id) || has_glyph(sim, id)),
        "a" => is(&|id| has_aura(sim, id)),
        "c" => is(&|id| is_specialization(sim, id)),
        "l" => is(&|id| loot_role(sim) == Some(id)),
        "q" => is(&|id| {
            let completed = &sim.quest_log_entries.completed_quest_ids;
            completed.contains(&(id as i32))
        }),
        "v" => is(&|id| sim.world.earned_achievements.contains(&(id as i32))),
        "diff" => is(&|id| sim.world.instance_difficulty == id as i32),
        "ml" => Some(sim.player_xp.is_max_level),
        "fac" => Some(sim.player.is_horde()),
        "e" | "p" | "pc" | "ws" | "we" => Some(false),
        _ => None,
    }
}

/// INFERRED: the player has the spell of a glyph while a socket has the glyph. The texts of 151
/// class spells name such a spell.
#[cfg(feature = "client-mists")]
fn has_glyph(sim: &SimState, id: u32) -> bool {
    sim.mists_glyphs.give_spell(id)
}

#[cfg(not(feature = "client-mists"))]
fn has_glyph(_sim: &SimState, _id: u32) -> bool {
    false
}

/// An aura of the player. INFERRED: the server sends each passive spell that the player has as an aura, also the
/// hidden ones of the class and of the specialization. Lua does not show them.
/// A buff of the player, or a passive spell that the player has.
pub(crate) fn has_aura(sim: &SimState, id: u32) -> bool {
    let mut buffs = sim.player.buffs.iter();
    buffs.any(|aura| aura.spell_id as u32 == id)
        || crate::spell_lookup::has_flag(id, SpellFlag::Passive)
            && (player_knows_spell(sim, id)
                || is_of_class(sim, id)
                || is_of_specialization(sim, id))
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-mists"))]
fn is_of_class(sim: &SimState, id: u32) -> bool {
    use sim_data_profile::passive_auras::CLASS_PASSIVES;
    let class = sim.player.class_index as u32;
    CLASS_PASSIVES.binary_search(&(class, id)).is_ok()
}

/// No text of the other clients names such a spell.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-mists")))]
fn is_of_class(_sim: &SimState, _id: u32) -> bool {
    false
}

fn is_of_specialization(sim: &SimState, id: u32) -> bool {
    active_specialization(sim).is_some_and(|spec| specialization_has(spec.id, id))
}

#[cfg(feature = "retail-12-1-5")]
fn specialization_has(specialization: u32, id: u32) -> bool {
    let mut spells = crate::spec_display_spells::spells_for_spec(specialization);
    spells.any(|spell| spell.spell_id == id)
}

#[cfg(feature = "client-mists")]
fn specialization_has(specialization: u32, id: u32) -> bool {
    use sim_data_profile::passive_auras::SPECIALIZATION_PASSIVES;
    SPECIALIZATION_PASSIVES
        .binary_search(&(specialization, id))
        .is_ok()
}

/// The other clients have no `SpecializationSpells`.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-mists")))]
fn specialization_has(_specialization: u32, _id: u32) -> bool {
    false
}

pub(super) fn active_specialization(sim: &SimState) -> Option<&'static SpecInfo> {
    let place = usize::try_from(sim.player.active_spec_index - 1).ok()?;
    specializations::specs_for_class(sim.player.class_index as u32).nth(place)
}

/// VERIFIED: the place of the specialization in its class. 0 is no specialization, or the one of a new player.
fn is_specialization(sim: &SimState, number: u32) -> bool {
    const INITIAL: u32 = 4;
    let place = active_specialization(sim).map(|spec| spec.order_index);
    match number {
        0 => place.is_none_or(|place| place == INITIAL),
        _ => place == Some(number - 1),
    }
}

/// The loot specialization, or the active one.
pub(super) fn loot_specialization(sim: &SimState) -> Option<&'static SpecInfo> {
    let chosen = specializations::spec_by_id(sim.loot_specialization);
    chosen.or_else(|| active_specialization(sim))
}

fn loot_role(sim: &SimState) -> Option<u32> {
    Some(match loot_specialization(sim)?.role {
        "TANK" => 0,
        "HEALER" => 1,
        _ => 2,
    })
}

#[cfg(test)]
mod tests;

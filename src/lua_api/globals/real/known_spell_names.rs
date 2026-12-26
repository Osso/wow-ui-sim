//! The spell of the player's books that a spell text names on Mists, Era, Anniversary and
//! Forever. Wrath uses the slots of its own spellbook (`wrath_spell_slots`). The callers are
//! in `combat_verbs`.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::spellbook_data::{
    known_name_spells, spell_metadata, split_spell_subtext,
};
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use std::cmp::Reverse;

/// ID, name and subtext of a spell.
type Row<'a> = (u32, &'a str, &'a str);

/// The known spell that `Name`, `Name()` or `Name(subtext)` names, in any case. A hidden, future
/// or off-spec spell has no name here (Mists: answer 275), a mount has one (answer 303). The
/// whole text is a name first (clean room request 105). A subtext that no known spell has gives
/// nothing.
pub(crate) fn known_spell_for_text(state: &LuaState, text: &str) -> Option<u32> {
    let sim = borrow_state(state).ok()?;
    let rows: Vec<Row> = known_name_spells(&sim)
        .filter_map(|id| {
            let (name, subtext, _) = spell_metadata(id)?;
            Some((id, name, subtext))
        })
        .collect();
    find_by_text(&rows, text)
}

/// [`known_spell_for_text`] for the pet book, which shows the names of its own rows.
pub(crate) fn pet_spell_for_text(state: &LuaState, text: &str) -> Option<u32> {
    let sim = borrow_state(state).ok()?;
    let spells = sim.pet.spells.iter();
    let rows: Vec<Row> = spells
        .map(|spell| (spell.spell_id, &*spell.name, &*spell.subtext))
        .collect();
    find_by_text(&rows, text)
}

fn find_by_text(rows: &[Row], text: &str) -> Option<u32> {
    find_row(rows, text, "").or_else(|| {
        let (name, subtext) = split_spell_subtext(text)?;
        find_row(rows, name, subtext)
    })
}

/// Mists prefers the spell without a subtext to the highest rank number (VERIFIED code,
/// INFERRED gate). Of two equal spells the lower ID wins.
fn find_row(rows: &[Row], name: &str, subtext: &str) -> Option<u32> {
    let name = name.to_lowercase();
    let subtext = subtext.to_lowercase();
    rows.iter()
        .filter(|(_, own_name, own_subtext)| {
            own_name.to_lowercase() == name
                && (subtext.is_empty() || own_subtext.to_lowercase() == subtext)
        })
        .max_by_key(|&&(id, _, own_subtext)| {
            let is_preferred = ACTIVE == ClientProfile::Mists && own_subtext.is_empty();
            (is_preferred, rank_number(own_subtext), Reverse(id))
        })
        .map(|&(id, _, _)| id)
}

fn rank_number(subtext: &str) -> u32 {
    let digits: String = subtext.chars().filter(char::is_ascii_digit).collect();
    digits.parse().unwrap_or(0)
}

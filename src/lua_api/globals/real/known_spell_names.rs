//! The known spell that a spell text names on Mists, Era, Anniversary and Forever. Wrath
//! uses the slots of its own spellbook (`wrath_spell_slots`). The callers are in
//! `combat_verbs`.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::spellbook_data::{spell_metadata, split_spell_subtext};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use rilua::vm::state::LuaState;
use std::cmp::Reverse;

/// The known spell of `Name`, `Name()` or `Name(subtext)`, in any case. The whole text is
/// a name first (clean room request 105). A subtext that no known spell has gives nothing.
pub(crate) fn known_spell_for_text(state: &LuaState, text: &str) -> Option<u32> {
    let sim = borrow_state(state).ok()?;
    find_known_spell(&sim, text, "").or_else(|| {
        let (name, subtext) = split_spell_subtext(text)?;
        find_known_spell(&sim, name, subtext)
    })
}

/// Mists prefers the spell without a subtext to the highest rank number (VERIFIED code,
/// INFERRED gate). Of two equal spells the lower ID wins.
fn find_known_spell(sim: &SimState, name: &str, subtext: &str) -> Option<u32> {
    let name = name.to_lowercase();
    let subtext = subtext.to_lowercase();
    sim.known_spells
        .iter()
        .copied()
        .filter_map(|id| Some((id, spell_metadata(id)?)))
        .filter(|(_, (known_name, known_subtext, _))| {
            known_name.to_lowercase() == name
                && (subtext.is_empty() || known_subtext.to_lowercase() == subtext)
        })
        .max_by_key(|&(id, (_, known_subtext, _))| {
            let is_preferred = ACTIVE == ClientProfile::Mists && known_subtext.is_empty();
            (is_preferred, rank_number(known_subtext), Reverse(id))
        })
        .map(|(id, _)| id)
}

fn rank_number(subtext: &str) -> u32 {
    let digits: String = subtext.chars().filter(char::is_ascii_digit).collect();
    digits.parse().unwrap_or(0)
}

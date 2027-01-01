//! Wrath spellbook slot queries. Slot records that the scenario supplies for the player's
//! book replace the book of known spells.

use crate::lua_api::globals::spellbook_data::split_spell_subtext;
#[cfg(feature = "client-wrath")]
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
#[cfg(feature = "client-wrath")]
use rilua::vm::state::LuaState;
use std::borrow::Cow;
use std::collections::HashMap;

#[cfg(feature = "client-wrath")]
use super::wrath_spellbook::known_slots;

#[cfg(not(feature = "client-wrath"))]
fn known_slots(_sim: &SimState) -> impl Iterator<Item = (u32, SpellSlot)> {
    std::iter::empty()
}

#[derive(Clone)]
pub struct SpellSlot {
    pub spell_id: u32,
    pub name: String,
    pub rank: String,
    pub icon: String,
    pub eligible_trade_skill_line: Option<u32>,
    pub shapeshift_form: Option<u32>,
}

pub type SpellSlots = HashMap<(String, u32), SpellSlot>;

pub fn find_named_spell(slots: &SpellSlots, name: &str, rank: &str) -> Option<SpellSlot> {
    let name = name.to_lowercase();
    let rank = rank.to_lowercase();
    slots
        .iter()
        .filter(|(_, record)| {
            record.name.to_lowercase() == name
                && (rank.is_empty() || record.rank.to_lowercase() == rank)
        })
        .max_by(
            |((left_book, left_slot), _), ((right_book, right_slot), _)| {
                (left_slot, left_book).cmp(&(right_slot, right_book))
            },
        )
        .map(|(_, record)| record.clone())
}

/// `name` or `name(rank)`.
pub fn find_spell_text(sim: &SimState, text: &str) -> Option<SpellSlot> {
    let slots = &visible_slots(sim);
    find_named_spell(slots, text, "").or_else(|| {
        let (base, rank) = split_spell_subtext(text)?;
        find_named_spell(slots, base, rank)
    })
}

/// The spell of the player's Wrath spellbook that `/cast` text names.
#[cfg(feature = "client-wrath")]
pub(crate) fn spell_id_for_text(state: &LuaState, text: &str) -> Option<u32> {
    let sim = borrow_state(state).ok()?;
    find_spell_text(&sim, text).map(|record| record.spell_id)
}

pub fn has_supplied_book(sim: &SimState) -> bool {
    sim.wrath_spell_slots
        .keys()
        .any(|(book, _)| book == "spell")
}

pub fn visible_slots(sim: &SimState) -> Cow<'_, SpellSlots> {
    if has_supplied_book(sim) {
        return Cow::Borrowed(&sim.wrath_spell_slots);
    }
    let mut slots = sim.wrath_spell_slots.clone();
    slots.extend(known_slots(sim).map(|(slot, record)| (("spell".to_string(), slot), record)));
    Cow::Owned(slots)
}

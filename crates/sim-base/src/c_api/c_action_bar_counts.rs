//! The count of an action slot: its item, or the casts of its spell. See
//! `docs/specs/action-count-outputs.md`. Formatter domains and privacy policies are inferred.

use super::action_macros::{MacroTarget, action_target, clear_slot};
use super::item_count::action_item_count;
use super::item_spell::taught_spell;
use crate::lua_api::SimState;
use crate::lua_api::globals::spellbook_data::player_knows_spell;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;
use std::collections::BTreeSet;

/// The count or the charges of the items changed: their slots, also those of a macro, are read again.
/// VERIFIED on Retail and Mists (clean room answer 308, C and E).
pub fn refresh_item_slots(state: &mut LuaState, items: &BTreeSet<u32>) -> LuaResult<()> {
    if items.is_empty() {
        return Ok(());
    }
    for (slot, item_id) in item_slots(state, items)? {
        show_learned_spell(&mut *borrow_state_mut(state)?, slot, item_id);
        let argument = Val::Num(f64::from(slot));
        dispatch_event_now(state, "ACTIONBAR_SLOT_CHANGED", &[argument])?;
    }
    Ok(())
}

fn item_slots(state: &mut LuaState, items: &BTreeSet<u32>) -> LuaResult<Vec<(u32, u32)>> {
    let mut candidates: Vec<u32> = {
        let sim = borrow_state(state)?;
        let macros = sim.action_macros.keys();
        sim.action_collections
            .keys()
            .chain(macros)
            .copied()
            .collect()
    };
    candidates.sort_unstable();
    let mut slots = Vec::new();
    for slot in candidates {
        if let Some(MacroTarget::Item(item_id)) = action_target(state, slot)?
            && items.contains(&item_id)
        {
            slots.push((slot, item_id));
        }
    }
    Ok(slots)
}

/// VERIFIED (answer 308, C): after the last item that is no weapon, the slot changes to the spell
/// that the item teaches, if the player knows it. A macro keeps its slot.
fn show_learned_spell(sim: &mut SimState, slot: u32, item_id: u32) {
    const WEAPON_CLASS: u8 = 2;
    let is_weapon = sim
        .item_info(item_id)
        .is_some_and(|item| item.item_class == Some(WEAPON_CLASS));
    if is_weapon || sim.action_macros.contains_key(&slot) || action_item_count(sim, item_id) > 0 {
        return;
    }
    if let Some(spell_id) = taught_spell(item_id)
        && player_knows_spell(sim, spell_id)
    {
        clear_slot(sim, slot);
        sim.action_bars.insert(slot, spell_id);
    }
}

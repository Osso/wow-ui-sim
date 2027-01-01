use crate::c_api::cursor_return;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::CollectionAction;
use crate::lua_api::state_types::CursorInfo;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

/// The changed slot. VERIFIED for a place on Retail, PTR, Forever and Mists (clean room 353),
/// INFERRED for a pickup, Era and Anniversary. Wrath: UNKNOWN, so it keeps the value 0 for all slots.
pub fn fire_actionbar_slot_changed(state: &mut LuaState, slot: u32) {
    let event_slot = if ACTIVE == ClientProfile::Wrath {
        0
    } else {
        slot
    };
    fire_named_event_state(
        state,
        "ACTIONBAR_SLOT_CHANGED",
        &[Val::Num(f64::from(event_slot))],
    );
}

/// Coalesce cooldown refreshes until the next update tick (R29).
pub fn queue_actionbar_update_cooldown(state: &mut LuaState) -> LuaResult<()> {
    borrow_state_mut(state)?.actionbar_cooldown_update_pending = true;
    Ok(())
}

pub fn cancel_cursor_payload(state: &mut LuaState) -> LuaResult<bool> {
    cursor_return::return_then(state, |state| clear_cursor_payload(state).map(|_| ()))
}

pub fn clear_cursor_payload(state: &mut LuaState) -> LuaResult<u32> {
    cursor_model::clear_and_announce(state)?;
    Ok(0)
}

pub fn action_cursor(sim: &SimState, slot: u32) -> Option<CursorInfo> {
    if let Some(action) = sim.action_collections.get(&slot) {
        return Some(action.cursor());
    }
    if let Some(&outfit_id) = sim.action_outfits.get(&slot) {
        Some(CursorInfo::TransmogOutfit { outfit_id })
    } else if let Some(&macro_index) = sim.action_macros.get(&slot) {
        Some(CursorInfo::Macro { macro_index })
    } else {
        sim.action_bars
            .get(&slot)
            .copied()
            .map(|spell_id| CursorInfo::Action { slot, spell_id })
    }
}

pub fn classify_item_id_action(sim: &SimState, id: u32) -> CollectionAction {
    if sim
        .world
        .toys
        .iter()
        .any(|toy| toy.item_id == id && toy.is_collected)
    {
        CollectionAction::Toy(id)
    } else {
        CollectionAction::Item(id)
    }
}

//! Item use: the confirmation prompts and the actions that answer them
//! (WM44-C, WM44-D, clean room answer 164).

use super::item_cast::submit_item_use;
use super::item_equip::ensure_identity;
use super::item_equip::find_identity_slot;
use super::item_equip::is_locked_at;
use crate::c_api::guild_charter::open_used_charter;
use crate::c_api::item_location::ItemSlot;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use sim_items::c_api::item_spell::item_use_confirm::publish_prompt;
pub(super) use sim_items::c_api::item_spell::item_use_confirm::refuse_item_use;
use sim_items::c_api::item_spell::item_use_confirm::select_prompt;

/// Use the item at a slot, on the unit or on the current target. The first prompt that applies holds it as pending and
/// stops; without one the use is submitted. VERIFIED
/// (answer 260, Retail and Mists): a locked slot ends the use without an error.
pub(crate) fn use_item_at(
    state: &mut LuaState,
    slot: ItemSlot,
    unit: Option<&str>,
) -> LuaResult<()> {
    if is_locked_at(&*borrow_state(state)?, slot) {
        return Ok(());
    }
    if open_used_charter(state, slot)? {
        return Ok(());
    }
    let prompt = {
        let mut sim = borrow_state_mut(state)?;
        let prompt = select_prompt(&sim, slot);
        if prompt.is_some() {
            sim.pending_item_use = ensure_identity(&mut sim, slot);
        }
        prompt
    };
    match prompt {
        Some(prompt) => publish_prompt(state, prompt),
        None => submit_item_use(state, slot, unit).map(drop),
    }
}

/// ItemDocumentation.lua of every client but Wrath, which has globals and no `C_Item`.
pub(super) fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    for (name, callback) in [
        ("ConfirmBindOnUse", confirm_on_use as rilua::RustFn),
        ("ConfirmNoRefundOnUse", confirm_on_use),
        ("ConfirmOnUse", confirm_on_use),
        ("EndBoundTradeable", end_bound_tradeable),
    ] {
        table_set_rust_fn_static(state, table, name, callback)?;
    }
    Ok(())
}

/// `ConfirmOnUse` and `ConfirmNoRefundOnUse` share one helper and read no arguments.
pub(crate) fn confirm_on_use(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_pending_use(state)?;
    Ok(0)
}

/// Only `itemconsume` uses the pending item. The `itemenchant`, `gem` and
/// `spellenchant` branches read enchant, socket and spell pending state that no
/// simulator action produces, so they find nothing to submit (WM44-D).
pub(crate) fn end_bound_tradeable(state: &mut LuaState) -> LuaResult<u32> {
    let branch = String::from_stack(state, 1)?;
    if branch == "itemconsume" {
        dispatch_pending_use(state)?;
    }
    Ok(0)
}

/// Dispatch the resolved pending item, then clear it even after a miss or
/// refusal (WM44-C). INFERRED: the use goes to the current target, because the pending
/// state holds only the item.
fn dispatch_pending_use(state: &mut LuaState) -> LuaResult<()> {
    let slot = {
        let sim = borrow_state(state)?;
        sim.pending_item_use
            .and_then(|identity| find_identity_slot(&sim, identity))
    };
    let submitted = match slot {
        Some(slot) if !refuse_item_use(state, slot, "C_Item.ConfirmOnUse")? => {
            submit_item_use(state, slot, None)
        }
        _ => Ok(false),
    };
    borrow_state_mut(state)?.pending_item_use = None;
    submitted.map(drop)
}

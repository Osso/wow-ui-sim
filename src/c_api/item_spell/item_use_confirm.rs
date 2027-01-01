//! Item use: the confirmation prompts and the actions that answer them
//! (WM44-C, WM44-D, clean room answer 164).

use super::item_cast::submit_item_use;
use super::item_effects::selected_use_spell;
use super::item_equip::{
    OwnedItemEquipInputs, ensure_identity, find_identity_slot, identity_at, is_locked_at,
    is_refundable,
};
use crate::c_api::item_location::ItemSlot;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::protected_globals::refused_inside;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

const BIND_ON_USE: u8 = 3;

#[derive(Debug, Clone, Copy)]
enum UsePrompt {
    Bind,
    BeforeUse,
    NoRefund,
    EndBoundTradeable,
}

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
    #[cfg(feature = "client-wrath")]
    if crate::lua_api::globals::real::wrath_arena_teams::charter::open_used_charter(state, slot)? {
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

/// Binding and refund also follow from the item. The item flag of `CONFIRM_BEFORE_USE`
/// is not in the item data, so only a supplied answer selects it.
fn select_prompt(sim: &SimState, slot: ItemSlot) -> Option<UsePrompt> {
    let item_id = slot.item_id(sim)?;
    let default_inputs = OwnedItemEquipInputs::default();
    let inputs = identity_at(sim, slot)
        .and_then(|identity| sim.item_equip.inputs.get(&identity))
        .unwrap_or(&default_inputs);
    let (binds, refundable) = item_prompts(sim, item_id, inputs);
    let supplied = inputs.use_prompts;
    [
        (supplied.bind || binds, UsePrompt::Bind),
        (supplied.before_use, UsePrompt::BeforeUse),
        (supplied.no_refund || refundable, UsePrompt::NoRefund),
        (supplied.end_bound_tradeable, UsePrompt::EndBoundTradeable),
    ]
    .into_iter()
    .find_map(|(selected, prompt)| selected.then_some(prompt))
}

/// Whether the item itself asks for the binding and the refund prompt. No Wrath frame
/// handles `USE_NO_REFUND_CONFIRM`.
fn item_prompts(sim: &SimState, item_id: u32, inputs: &OwnedItemEquipInputs) -> (bool, bool) {
    let bonding = sim.item_info(item_id).map(|item| item.bonding);
    // INFERRED: the binding guard is that the item is not bound yet.
    let binds = bonding == Some(BIND_ON_USE) && inputs.bound_marker == 0;
    let refundable = ACTIVE != ClientProfile::Wrath && is_refundable(inputs);
    (binds, refundable)
}

/// The first three prompts have no arguments; END_BOUND_TRADEABLE has one.
fn publish_prompt(state: &mut LuaState, prompt: UsePrompt) -> LuaResult<()> {
    let event = match prompt {
        UsePrompt::Bind => "USE_BIND_CONFIRM",
        UsePrompt::BeforeUse => "CONFIRM_BEFORE_USE",
        UsePrompt::NoRefund => "USE_NO_REFUND_CONFIRM",
        UsePrompt::EndBoundTradeable => {
            let branch = create_string(state, "itemconsume");
            return dispatch_event_now(state, "END_BOUND_TRADEABLE", &[branch]);
        }
    };
    dispatch_event_now(state, event, &[] as &[Val])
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

/// The use of the item is refused, not the call (VERIFIED, clean room 632). INFERRED: an item without
/// a use spell has no check.
pub(super) fn refuse_item_use(
    state: &mut LuaState,
    slot: ItemSlot,
    function: &str,
) -> LuaResult<bool> {
    let item_id = slot.item_id(&*borrow_state(state)?);
    let has_use = item_id.is_some_and(|item_id| selected_use_spell(item_id).is_some());
    Ok(has_use && refused_inside(state, function)?)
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

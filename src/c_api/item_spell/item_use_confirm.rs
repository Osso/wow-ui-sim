//! Item use: the confirmation prompts and the actions that answer them
//! (WM44-C, WM44-D, clean room answer 164).
//!
//! Confirmed use enters the same container-use request model as
//! `C_Container.UseContainerItem`; casting and server results are not modeled.

use super::item_equip::{
    OwnedItemEquipInputs, ensure_identity, find_identity_slot, identity_at, is_locked_at,
    is_refundable,
};
use crate::c_api::container_inventory::submit_item_use;
use crate::c_api::item_location::ItemSlot;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const BIND_ON_USE: u8 = 3;

#[derive(Debug, Clone, Copy)]
enum UsePrompt {
    Bind,
    BeforeUse,
    NoRefund,
    EndBoundTradeable,
}

/// Use the item at a slot. The first prompt that applies holds it as pending and
/// stops; without one the use is submitted. VERIFIED
/// (answer 260, Retail and Mists): a locked slot ends the use without an error.
pub(crate) fn use_item_at(state: &mut LuaState, slot: ItemSlot) -> LuaResult<()> {
    if is_locked_at(&*borrow_state(state)?, slot) {
        return Ok(());
    }
    let prompt = {
        let mut sim = borrow_state_mut(state)?;
        let prompt = select_prompt(&sim, slot);
        match prompt {
            Some(_) => {
                let identity = ensure_identity(&mut sim, slot);
                sim.pending_item_use = identity;
            }
            None => submit_item_use(&mut sim, slot),
        }
        prompt
    };
    match prompt {
        Some(prompt) => publish_prompt(state, prompt),
        None => Ok(()),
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

/// Whether the item itself asks for the binding and the refund prompt. Not on Wrath:
/// its `USE_BIND` popup calls `ConfirmBindOnUse`, which is not published (UNKNOWN,
/// answer 163), and no frame handles `USE_NO_REFUND_CONFIRM`.
fn item_prompts(sim: &SimState, item_id: u32, inputs: &OwnedItemEquipInputs) -> (bool, bool) {
    if ACTIVE == ClientProfile::Wrath {
        return (false, false);
    }
    let bonding = sim.item_info(item_id).map(|item| item.bonding);
    // INFERRED: the binding guard is that the item is not bound yet.
    let binds = bonding == Some(BIND_ON_USE) && inputs.bound_marker == 0;
    (binds, is_refundable(inputs))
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

/// `ConfirmOnUse` and `ConfirmNoRefundOnUse` share one helper and read no arguments.
pub(super) fn confirm_on_use(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_pending_use(state)?;
    Ok(0)
}

/// Only `itemconsume` uses the pending item. The `itemenchant`, `gem` and
/// `spellenchant` branches read enchant, socket and spell pending state that no
/// simulator action produces, so they find nothing to submit (WM44-D).
pub(super) fn end_bound_tradeable(state: &mut LuaState) -> LuaResult<u32> {
    let branch = String::from_stack(state, 1)?;
    if branch == "itemconsume" {
        dispatch_pending_use(state)?;
    }
    Ok(0)
}

/// Dispatch the resolved pending item, then clear it even after a miss or
/// refusal (WM44-C).
fn dispatch_pending_use(state: &mut LuaState) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let slot = sim
        .pending_item_use
        .and_then(|identity| find_identity_slot(&sim, identity));
    if let Some(slot) = slot {
        submit_item_use(&mut sim, slot);
    }
    sim.pending_item_use = None;
    Ok(())
}

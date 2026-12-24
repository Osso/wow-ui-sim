//! Retail `C_Item.UseItemByName` ordinary path (WM34-B, WM68); the other
//! clients register the same path (INFERRED). `/use <name>` reaches it through
//! the vendor `SecureCmdUseItem`.
//!
//! The optional target is read but not modeled; the special-item and early
//! `END_BOUND_TRADEABLE` paths have UNKNOWN conditions.

use super::item_equip::{
    UsePromptInputs, ensure_identity, equip_used_bag_item, find_carried_item, find_root_item,
};
use crate::c_api::container_inventory::submit_item_use;
use crate::c_api::item_location::ItemSlot;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn use_item_by_name(state: &mut LuaState) -> LuaResult<u32> {
    let value = crate::lua_bridge::stack_val(state, 1);
    let item = rilua::table_security::unwrap_secret(state, value)?;
    let item_id = super::parse_item_id_key(state, item)
        .ok_or_else(|| rilua::runtime_error("C_Item.UseItemByName: expected itemInfo"))?;
    let slot = find_usable_copy(&*borrow_state(state)?, item_id);
    let Some(slot) = slot else {
        return Ok(0);
    };
    // A bag item that a slot takes is equipped, as by a right click (INFERRED).
    if let ItemSlot::Bag(bag, index) = slot
        && equip_used_bag_item(state, (bag, index))?
    {
        return Ok(0);
    }
    let prompt = prompt_or_submit(&mut *borrow_state_mut(state)?, slot);
    if let Some(prompt) = prompt {
        publish_prompt(state, prompt)?;
    }
    Ok(0)
}

/// The first selected prompt holds the item as pending; without one the use is
/// submitted.
fn prompt_or_submit(sim: &mut SimState, slot: ItemSlot) -> Option<UsePrompt> {
    let identity = ensure_identity(sim, slot)?;
    let prompts = sim
        .item_equip
        .inputs
        .get(&identity)
        .map(|inputs| inputs.use_prompts)
        .unwrap_or_default();
    let prompt = select_prompt(prompts);
    match prompt {
        Some(_) => sim.pending_item_use = Some(identity),
        None => submit_item_use(sim, slot),
    }
    prompt
}

/// Player, nonzero ID and metadata gates, then player-root slots before
/// carried bags; the first match wins (WM68).
fn find_usable_copy(sim: &SimState, item_id: u32) -> Option<ItemSlot> {
    // The client's own record: the specialization table holds Retail items only.
    let has_metadata = sim.item_kind(item_id).is_some();
    if !sim.player.present || item_id == 0 || !has_metadata {
        return None;
    }
    find_root_item(sim, item_id).or_else(|| find_carried_item(sim, item_id))
}

#[derive(Debug, Clone, Copy)]
enum UsePrompt {
    Bind,
    BeforeUse,
    NoRefund,
    EndBoundTradeable,
}

fn select_prompt(prompts: UsePromptInputs) -> Option<UsePrompt> {
    [
        (prompts.bind, UsePrompt::Bind),
        (prompts.before_use, UsePrompt::BeforeUse),
        (prompts.no_refund, UsePrompt::NoRefund),
        (prompts.end_bound_tradeable, UsePrompt::EndBoundTradeable),
    ]
    .into_iter()
    .find_map(|(selected, prompt)| selected.then_some(prompt))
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

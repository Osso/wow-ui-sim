use super::item_effects::selected_use_spell;
use super::item_equip::OwnedItemEquipInputs;
use super::item_equip::identity_at;
use super::item_equip::is_refundable;
use crate::c_api::item_location::ItemSlot;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::protected_globals::refused_inside;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::create_string;
use crate::lua_api::state::SimState;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const BIND_ON_USE: u8 = 3;

#[derive(Debug, Clone, Copy)]
pub enum UsePrompt {
    Bind,
    BeforeUse,
    NoRefund,
    EndBoundTradeable,
}

/// Binding and refund also follow from the item. The item flag of `CONFIRM_BEFORE_USE`
/// is not in the item data, so only a supplied answer selects it.
pub fn select_prompt(sim: &SimState, slot: ItemSlot) -> Option<UsePrompt> {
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
pub fn publish_prompt(state: &mut LuaState, prompt: UsePrompt) -> LuaResult<()> {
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

/// The use of the item is refused, not the call (VERIFIED, clean room 632). INFERRED: an item without
/// a use spell has no check.
pub fn refuse_item_use(state: &mut LuaState, slot: ItemSlot, function: &str) -> LuaResult<bool> {
    let item_id = slot.item_id(&*borrow_state(state)?);
    let has_use = item_id.is_some_and(|item_id| selected_use_spell(item_id).is_some());
    Ok(has_use && refused_inside(state, function)?)
}

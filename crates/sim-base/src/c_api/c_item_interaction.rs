use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::item_equip::PICKUP_LOCK_REASON;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::ItemLocationData;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub const ITEM_INTERACTION_CLOSE_SELECTOR: i32 = 44;

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ItemInteractionInfo {
    pub texture_kit: String,
    #[serde(rename = "openSoundKitID")]
    pub open_sound_kit_id: i32,
    #[serde(rename = "closeSoundKitID")]
    pub close_sound_kit_id: i32,
    pub title_text: String,
    pub tutorial_text: String,
    pub button_text: String,
    pub interaction_type: i32,
    pub flags: i32,
    pub description: Option<String>,
    pub button_tooltip: Option<String>,
    pub confirmation_description: Option<String>,
    pub slot_tooltip: Option<String>,
    pub cost: Option<f64>,
    pub currency_type_id: Option<i32>,
    pub drop_in_slot_sound_kit_id: Option<i32>,
    pub charge_info: Option<ChargeInfo>,
    pub interaction_spell_id: Option<u32>,
    pub conversion_costs: std::collections::HashMap<u32, ConversionCost>,
    #[serde(skip)]
    pub last_performed_item: Option<ItemInteractionRequest>,
}

#[derive(Clone, Debug)]
pub struct ItemInteractionRequest {
    pub item_id: u32,
    pub identity: u64,
    pub location: ItemLocationData,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChargeInfo {
    pub new_charge_amount: f64,
    pub recharge_rate: f64,
    pub time_to_next_charge: f64,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConversionCost {
    #[serde(rename = "currencyID")]
    pub currency_id: u32,
    pub amount: f64,
}

#[derive(Clone, Debug)]
pub struct PendingItem {
    pub item_id: u32,
    pub slot: ItemSlot,
    pub identity: u64,
    pub guid: Option<String>,
    pub location: ItemLocationData,
}

fn item_slot_from_location(location: &ItemLocationData) -> Option<ItemSlot> {
    match (
        location.bag_id,
        location.slot_index,
        location.equipment_slot_index,
    ) {
        (Some(bag), Some(index), None) => Some(ItemSlot::Bag(bag, index)),
        (None, None, Some(index)) => Some(ItemSlot::Equipment(index)),
        _ => None,
    }
}

/// VERIFIED (clean room 125, Retail 70688): a closed interaction forgets the pending item and
/// releases its lock. The item does not go on the cursor. INFERRED: no selection event.
pub(super) fn release_pending_item(state: &mut LuaState) -> LuaResult<()> {
    let pending = selected_pending_item(state)?;
    clear_selected_object(state)?;
    match pending {
        Some(pending) => set_selection_lock(state, &pending, false),
        None => Ok(()),
    }
}

pub fn selected_pending_item(state: &LuaState) -> LuaResult<Option<PendingItem>> {
    let Some(input) = borrow_state(state)?.item_interaction_tooltip_input.clone() else {
        return Ok(None);
    };
    let (Some(item_id), Some(identity), Some(location)) = (
        input.selected_item_id,
        input.selected_item_identity,
        input.selected_item_location,
    ) else {
        return Ok(None);
    };
    let Some(slot) = item_slot_from_location(&location) else {
        return Ok(None);
    };
    Ok(Some(PendingItem {
        item_id,
        slot,
        identity,
        guid: input.selected_item_guid,
        location,
    }))
}

pub fn set_selection_lock(state: &mut LuaState, item: &PendingItem, locked: bool) -> LuaResult<()> {
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        crate::c_api::item_spell::item_equip::set_lock_reason(
            &mut sim,
            item.slot,
            item.identity,
            PICKUP_LOCK_REASON,
            locked,
        )
    };
    if changed {
        crate::c_api::item_spell::item_equip::dispatch_lock_transition(state, item.slot, locked)?;
    }
    Ok(())
}

pub fn clear_selected_object(state: &mut LuaState) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if let Some(input) = sim.item_interaction_tooltip_input.as_mut() {
        clear_selected_object_fields(input);
    }
    Ok(())
}

pub fn clear_selected_object_fields(input: &mut crate::c_api::ItemInteractionTooltipInput) {
    input.object_kind = None;
    input.selected_item_guid = None;
    input.selected_item_id = None;
    input.selected_item_location = None;
    input.selected_item_identity = None;
}

//! Host-provided item-interaction frame data and pending-item lifecycle.
use super::helpers::ensure_namespace;
use crate::c_api::item_location::{ItemSlot, read_r88s_item_slot};
use crate::c_api::item_spell::item_equip::ensure_identity;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_api::state::ItemLocationData;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

const SET_PENDING_ITEM_USAGE: &str =
    "Usage: local success = C_ItemInteraction.SetPendingItem([item])";
pub(super) const ITEM_INTERACTION_CLOSE_SELECTOR: i32 = 44;
// VERIFIED (clean room 269, Retail 70688): a pickup and a selection have one lock reason. The
// lock of a held item comes from the cursor, so this bit is the reason after the cursor clear.
// INFERRED (simulator representation): the bit is not a native reason value.
const ITEM_INTERACTION_SELECTION_LOCK_REASON: u32 = 2;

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
    new_charge_amount: f64,
    recharge_rate: f64,
    time_to_next_charge: f64,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConversionCost {
    #[serde(rename = "currencyID")]
    currency_id: u32,
    amount: f64,
}

#[derive(Clone, Debug)]
struct PendingItem {
    item_id: u32,
    slot: ItemSlot,
    identity: u64,
    guid: Option<String>,
    location: ItemLocationData,
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if !ACTIVE.shares_retail_12_api() {
        return Ok(builder);
    }
    builder.set_function("SetItemInteractionScenario", set_item_interaction_scenario)
}

fn set_item_interaction_scenario(state: &mut LuaState) -> LuaResult<u32> {
    let interaction_type = read_i32(stack_val(state, 1), "interactionType")?;
    let accepted_item_ids = read_u32_array(state, 2)?;
    let selection_id = read_i32(stack_val(state, 3), "selectionID")?;
    let record_id = read_u32(stack_val(state, 4), "recordID")?;
    let info = read_scenario_frame_info(state, interaction_type)?;
    let mut sim = borrow_state_mut(state)?;
    sim.item_interaction = Some(info);
    sim.item_interaction_tooltip_input = Some(crate::c_api::ItemInteractionTooltipInput {
        pending_item_acceptance: accepted_item_ids
            .into_iter()
            .map(|item_id| ((interaction_type, item_id), true))
            .collect(),
        selection_id,
        record_id,
        ..crate::c_api::ItemInteractionTooltipInput::default()
    });
    Ok(0)
}

fn read_scenario_frame_info(
    state: &LuaState,
    interaction_type: i32,
) -> LuaResult<ItemInteractionInfo> {
    let mut info = match Option::<String>::from_stack(state, 5)? {
        Some(json) => serde_json::from_str(&json).map_err(|error| {
            rilua::runtime_error(format!("invalid item interaction descriptor: {error}"))
        })?,
        None => ItemInteractionInfo::default(),
    };
    info.interaction_type = interaction_type;
    Ok(info)
}

fn read_u32_array(state: &LuaState, position: i32) -> LuaResult<Vec<u32>> {
    let Val::Table(reference) = stack_val(state, position) else {
        return Err(rilua::runtime_error(
            "A_Admin.SetItemInteractionScenario: acceptedItemIDs must be a table",
        ));
    };
    let table = state
        .gc
        .tables
        .get(reference)
        .ok_or_else(|| rilua::runtime_error("acceptedItemIDs table is unavailable"))?;
    table
        .array_slice()
        .iter()
        .map(|value| read_u32(*value, "acceptedItemIDs"))
        .collect()
}

fn read_u32(value: Val, field: &str) -> LuaResult<u32> {
    match value {
        Val::Num(value)
            if value.is_finite()
                && value.fract() == 0.0
                && (0.0..=f64::from(u32::MAX)).contains(&value) =>
        {
            Ok(value as u32)
        }
        _ => Err(rilua::runtime_error(format!(
            "A_Admin.SetItemInteractionScenario: {field} must contain unsigned integers"
        ))),
    }
}

fn read_i32(value: Val, field: &str) -> LuaResult<i32> {
    match value {
        Val::Num(value)
            if value.is_finite()
                && value.fract() == 0.0
                && (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&value) =>
        {
            Ok(value as i32)
        }
        _ => Err(rilua::runtime_error(format!(
            "A_Admin.SetItemInteractionScenario: {field} must be a signed integer"
        ))),
    }
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_ItemInteraction")?;
    table_set_rust_fn_static(state, namespace, "GetItemInteractionInfo", get_info)?;
    if ACTIVE.shares_retail_12_api() {
        let item = ensure_namespace(state, "C_Item")?;
        // ItemDocumentation.lua:1408–1421; ItemUtil.lua:124 consumes this
        // alongside the existing pending-item acceptance model.
        table_set_rust_fn_static(
            state,
            item,
            "IsItemConvertibleAndValidForPlayer",
            is_item_convertible,
        )?;
    }
    if ACTIVE.shares_retail_12_api() {
        register_interaction_details(state, namespace)?;
    }
    register_pending_item_lifecycle(state, namespace)
}

fn register_pending_item_lifecycle(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    if !pending_item_lifecycle_available() {
        return Ok(());
    }
    // INFERRED publication pattern: R88o.2 q4 does not state registration flags.
    table_set_rust_fn_static(state, namespace, "SetPendingItem", set_pending_item)?;
    table_set_rust_fn_static(state, namespace, "ClearPendingItem", clear_pending_item)?;
    table_set_rust_fn_static(state, namespace, "InitializeFrame", initialize_frame)?;
    table_set_rust_fn_static(state, namespace, "Reset", reset)?;
    table_set_rust_fn_static(state, namespace, "CloseUI", close_ui)
}

fn pending_item_lifecycle_available() -> bool {
    matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    )
}

fn get_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(info) = borrow_state(state)?.item_interaction.clone() else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let table = create_table(state);
    state.push(table);
    publish_text(state, table, &info);
    publish_numbers(state, table, &info);
    Ok(1)
}

fn publish_text(state: &mut LuaState, table: Val, info: &ItemInteractionInfo) {
    for (key, value) in [
        ("textureKit", Some(&info.texture_kit)),
        ("titleText", Some(&info.title_text)),
        ("tutorialText", Some(&info.tutorial_text)),
        ("buttonText", Some(&info.button_text)),
        ("description", info.description.as_ref()),
        ("buttonTooltip", info.button_tooltip.as_ref()),
        (
            "confirmationDescription",
            info.confirmation_description.as_ref(),
        ),
        ("slotTooltip", info.slot_tooltip.as_ref()),
    ] {
        if let Some(value) = value {
            let value = create_string(state, value);
            table_set(state, table, key, value);
        }
    }
}

fn publish_numbers(state: &mut LuaState, table: Val, info: &ItemInteractionInfo) {
    for (key, value) in [
        ("openSoundKitID", Some(f64::from(info.open_sound_kit_id))),
        ("closeSoundKitID", Some(f64::from(info.close_sound_kit_id))),
        ("interactionType", Some(f64::from(info.interaction_type))),
        ("flags", Some(f64::from(info.flags))),
        ("cost", info.cost),
        ("currencyTypeId", info.currency_type_id.map(f64::from)),
        (
            "dropInSlotSoundKitId",
            info.drop_in_slot_sound_kit_id.map(f64::from),
        ),
    ] {
        if let Some(value) = value {
            table_set(state, table, key, Val::Num(value));
        }
    }
}

fn set_pending_item(state: &mut LuaState) -> LuaResult<u32> {
    let location = crate::c_api::tooltip_getter_args::allowed_when_untainted(
        state,
        1,
        "C_ItemInteraction.SetPendingItem",
    )?;
    let candidate = find_or_assign_pending_item(state, location.clone())?;
    let success = update_pending_selection(state, candidate, location)?;
    state.push(Val::Bool(success));
    Ok(1)
}

fn find_or_assign_pending_item(
    state: &mut LuaState,
    location: Val,
) -> LuaResult<Option<PendingItem>> {
    if location.is_nil() {
        return Ok(None);
    }
    let slot = read_r88s_item_slot(state, location.clone())
        .map_err(|_| rilua::stdlib::arg_error(state, 1, SET_PENDING_ITEM_USAGE))?;
    let item = {
        let mut sim = borrow_state_mut(state)?;
        slot.item_id(&sim)
            .filter(|&item_id| item_id != 0)
            .and_then(|item_id| Some((item_id, ensure_identity(&mut sim, slot)?)))
    };
    let (item_id, identity) =
        item.ok_or_else(|| rilua::stdlib::arg_error(state, 1, SET_PENDING_ITEM_USAGE))?;
    Ok(Some(pending_item(item_id, slot, identity)))
}

fn pending_item(item_id: u32, slot: ItemSlot, identity: u64) -> PendingItem {
    let guid = match slot {
        ItemSlot::Bag(bag, index) => Some(crate::c_api::item_spell::item_guid_for_bag_slot(
            bag, index, item_id,
        )),
        ItemSlot::Equipment(_) => None,
    };
    PendingItem {
        item_id,
        slot,
        identity,
        guid,
        location: item_location_data(slot),
    }
}

fn item_location_data(slot: ItemSlot) -> ItemLocationData {
    match slot {
        ItemSlot::Bag(bag, index) => ItemLocationData {
            bag_id: Some(bag),
            slot_index: Some(index),
            equipment_slot_index: None,
        },
        ItemSlot::Equipment(index) => ItemLocationData {
            bag_id: None,
            slot_index: None,
            equipment_slot_index: Some(index),
        },
    }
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

/// The one setter of `SetPendingItem` and `ClearPendingItem`. VERIFIED for Retail 70688 (clean
/// room 269); INFERRED for PTR and WoW Forever.
fn update_pending_selection(
    state: &mut LuaState,
    candidate: Option<PendingItem>,
    event_location: Val,
) -> LuaResult<bool> {
    if let Some(candidate) = candidate.as_ref()
        && is_selected_item(state, candidate)?
    {
        return Ok(true);
    }
    if let Some(previous) = selected_pending_item(state)? {
        set_selection_lock(state, &previous, false)?;
    }
    clear_selected_object(state)?;
    let kind = current_interaction_kind(state)?;
    let accepted = match candidate {
        Some(item) if host_observes_item_acceptance(state, kind, item.item_id)? => item,
        _ => {
            fire_selection_updated(state, Val::Nil)?;
            return Ok(false);
        }
    };
    store_selected_object(state, kind, &accepted)?;
    set_selection_lock(state, &accepted, true)?;
    fire_selection_updated(state, event_location)?;
    keep_lock_of_held_item(state)?;
    // INFERRED: a detached item whose source is taken stays on the cursor, so it is not lost.
    crate::lua_api::globals::inventory_verbs::cancel_cursor_payload(state)?;
    Ok(true)
}

/// VERIFIED (clean room 269, Retail 70688): this cursor clear does not remove the pickup lock,
/// also not that of another item. UNKNOWN: when native removes the lock of that other item.
fn keep_lock_of_held_item(state: &mut LuaState) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let Some(slot) = super::cursor_hold::held_slot(&sim) else {
        return Ok(());
    };
    if let Some(identity) = ensure_identity(&mut sim, slot) {
        crate::c_api::item_spell::item_equip::set_lock_reason(
            &mut sim,
            slot,
            identity,
            ITEM_INTERACTION_SELECTION_LOCK_REASON,
            true,
        );
    }
    Ok(())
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

fn is_selected_item(state: &LuaState, item: &PendingItem) -> LuaResult<bool> {
    Ok(borrow_state(state)?
        .item_interaction_tooltip_input
        .as_ref()
        .and_then(|input| input.selected_item_identity)
        == Some(item.identity))
}

fn selected_pending_item(state: &LuaState) -> LuaResult<Option<PendingItem>> {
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

fn set_selection_lock(state: &mut LuaState, item: &PendingItem, locked: bool) -> LuaResult<()> {
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        crate::c_api::item_spell::item_equip::set_lock_reason(
            &mut sim,
            item.slot,
            item.identity,
            ITEM_INTERACTION_SELECTION_LOCK_REASON,
            locked,
        )
    };
    if changed {
        crate::c_api::item_spell::item_equip::dispatch_lock_transition(state, item.slot, locked)?;
    }
    Ok(())
}

fn clear_selected_object(state: &mut LuaState) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if let Some(input) = sim.item_interaction_tooltip_input.as_mut() {
        clear_selected_object_fields(input);
    }
    Ok(())
}

fn clear_selected_object_fields(input: &mut crate::c_api::ItemInteractionTooltipInput) {
    input.object_kind = None;
    input.selected_item_guid = None;
    input.selected_item_id = None;
    input.selected_item_location = None;
    input.selected_item_identity = None;
}

fn store_selected_object(state: &mut LuaState, kind: i32, item: &PendingItem) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let input = sim
        .item_interaction_tooltip_input
        .get_or_insert_with(Default::default);
    input.object_kind = Some(kind);
    input.selected_item_guid.clone_from(&item.guid);
    input.selected_item_id = Some(item.item_id);
    input.selected_item_location = Some(item.location.clone());
    input.selected_item_identity = Some(item.identity);
    Ok(())
}

fn current_interaction_kind(state: &LuaState) -> LuaResult<i32> {
    Ok(borrow_state(state)?
        .item_interaction
        .as_ref()
        .map_or(0, |info| info.interaction_type))
}

fn is_item_convertible(state: &mut LuaState) -> LuaResult<u32> {
    const ITEM_CONVERSION: i32 = 4;
    let location = stack_val(state, 1);
    let item_id = super::item_spell::location_item(state, location).map(|(id, _)| id);
    let accepted = match item_id {
        Some(id) if current_interaction_kind(state)? == ITEM_CONVERSION => {
            host_observes_item_acceptance(state, ITEM_CONVERSION, id)?
        }
        _ => false,
    };
    state.push(Val::Bool(accepted));
    Ok(1)
}

fn host_observes_item_acceptance(state: &LuaState, kind: i32, item_id: u32) -> LuaResult<bool> {
    if !matches!(kind, 2 | 3 | 4) {
        return Ok(false);
    }
    // UNKNOWN: the ItemModified, RelatedKey and ItemConversion predicate tables
    // are not modeled; absent host observations reject without fabricated rows.
    Ok(borrow_state(state)?
        .item_interaction_tooltip_input
        .as_ref()
        .and_then(|input| input.pending_item_acceptance.get(&(kind, item_id)))
        .copied()
        .unwrap_or(false))
}

fn fire_selection_updated(state: &mut LuaState, object: Val) -> LuaResult<()> {
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "ITEM_INTERACTION_ITEM_SELECTION_UPDATED",
        &[object],
    )
}

fn clear_pending_item(state: &mut LuaState) -> LuaResult<u32> {
    update_pending_selection(state, None, Val::Nil)?;
    Ok(0)
}

fn initialize_frame(state: &mut LuaState) -> LuaResult<u32> {
    clear_selected_object(state)?;
    Ok(0)
}

fn reset(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let input = sim
        .item_interaction_tooltip_input
        .get_or_insert_with(Default::default);
    clear_selected_object_fields(input);
    input.selection_id = -1;
    input.record_id = 0;
    Ok(0)
}

fn close_ui(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::c_player_interaction_manager::clear_interaction_type(
        state,
        ITEM_INTERACTION_CLOSE_SELECTOR,
    )?;
    Ok(0)
}

// Both profiles: ItemInteractionUIDocumentation.lua:19,28,52,65.
fn register_interaction_details(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "GetChargeInfo", charge_info)?;
    table_set_rust_fn_static(state, ns, "GetItemConversionCurrencyCost", conversion_cost)?;
    table_set_rust_fn_static(state, ns, "GetItemInteractionSpellId", interaction_spell)?;
    table_set_rust_fn_static(state, ns, "PerformItemInteraction", perform_interaction)
}

fn charge_info(state: &mut LuaState) -> LuaResult<u32> {
    let info = borrow_state(state)?
        .item_interaction
        .as_ref()
        .and_then(|info| info.charge_info.clone())
        .ok_or_else(|| rilua::runtime_error("item interaction charge observation unavailable"))?;
    let table = create_table(state);
    state.push(table);
    for (key, value) in [
        ("newChargeAmount", info.new_charge_amount),
        ("rechargeRate", info.recharge_rate),
        ("timeToNextCharge", info.time_to_next_charge),
    ] {
        table_set(state, table, key, Val::Num(value));
    }
    Ok(1)
}

fn conversion_cost(state: &mut LuaState) -> LuaResult<u32> {
    let location = crate::c_api::tooltip_getter_args::allowed_when_untainted(
        state,
        1,
        "C_ItemInteraction.GetItemConversionCurrencyCost",
    )?;
    let slot = read_r88s_item_slot(state, location).map_err(|_| {
        rilua::runtime_error(
            "C_ItemInteraction.GetItemConversionCurrencyCost: invalid item location",
        )
    })?;
    let cost = {
        let sim = borrow_state(state)?;
        slot.item_id(&sim)
            .and_then(|id| sim.item_interaction.as_ref()?.conversion_costs.get(&id))
            .cloned()
    };
    // The original frame explicitly checks zero currency/amount for no cost.
    let (id, amount) = cost.map_or((0, 0.0), |cost| (cost.currency_id, cost.amount));
    let table = create_table(state);
    state.push(table);
    table_set(state, table, "currencyID", Val::Num(f64::from(id)));
    table_set(state, table, "amount", Val::Num(amount));
    Ok(1)
}

fn interaction_spell(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?
        .item_interaction
        .as_ref()
        .and_then(|info| info.interaction_spell_id)
        .ok_or_else(|| rilua::runtime_error("item interaction spell observation unavailable"))?;
    state.push(Val::Num(f64::from(id)));
    Ok(1)
}

// INFERRED: submit the selected item; the server determines the conversion result.
fn perform_interaction(state: &mut LuaState) -> LuaResult<u32> {
    let Some(pending) = selected_pending_item(state)? else {
        return Ok(0);
    };
    if let Some(info) = borrow_state_mut(state)?.item_interaction.as_mut() {
        info.last_performed_item = Some(ItemInteractionRequest {
            item_id: pending.item_id,
            identity: pending.identity,
            location: pending.location,
        });
    }
    Ok(0)
}

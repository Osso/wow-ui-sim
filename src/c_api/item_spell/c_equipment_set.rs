//! `C_EquipmentSet` namespace — the saved-loadout API consumed by
//! `Blizzard_UIPanels_Game/Mainline/PaperDollFrame.lua`'s
//! `EquipmentManagerPane`. The pane's flow is:
//!
//!   1. `CreateEquipmentSet(name, icon)` from the icon-picker dialog
//!   2. `EQUIPMENT_SETS_CHANGED` fires → `PaperDollEquipmentManagerPane_Update(true)`
//!   3. The pane reads `GetEquipmentSetIDs()` + `GetEquipmentSetInfo(id)`
//!      to populate its scroll box.
//!
//! Without (1) creating real state, (3) returns nothing and the new
//! set is invisible. Without (2) firing, the pane never refreshes
//! even if state changes.

mod retail_relocation;
mod wrath_relocation;

use crate::c_api::item_location::ItemSlot;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::state::SimState;
use std::collections::{BTreeSet, HashMap, HashSet};

use crate::c_api::ensure_namespace;
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, create_table, frame_ref,
    table_set_num, val_to_string,
};
use crate::lua_api::script_helpers::{
    get_event_listeners, get_scripts_for_dispatch, run_script_entry,
};
#[cfg(not(feature = "client-wowforever"))]
use crate::lua_api::state_types::CharacterStats;
use crate::lua_api::state_types::{CursorInfo, EquipmentSet, EquippedItem};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const EQUIPMENT_SETS_CHANGED: &str = "EQUIPMENT_SETS_CHANGED";
const EQUIPMENT_SWAP_PENDING: &str = "EQUIPMENT_SWAP_PENDING";
const EQUIPMENT_SWAP_FINISHED: &str = "EQUIPMENT_SWAP_FINISHED";

const C_EQUIPMENT_SET_METHODS: &[(&str, rilua::RustFn)] = &[
    ("CanUseEquipmentSets", c_can_use_equipment_sets),
    ("CreateEquipmentSet", c_create_equipment_set),
    ("DeleteEquipmentSet", c_delete_equipment_set),
    ("ModifyEquipmentSet", c_modify_equipment_set),
    ("SaveEquipmentSet", c_save_equipment_set),
    ("UseEquipmentSet", c_use_equipment_set),
    ("PickupEquipmentSet", c_pickup_equipment_set),
    ("GetEquipmentSetID", c_get_equipment_set_id),
    ("GetEquipmentSetIDs", c_get_equipment_set_ids),
    ("GetNumEquipmentSets", c_get_num_equipment_sets),
    ("GetEquipmentSetInfo", c_get_equipment_set_info),
    (
        "GetEquipmentSetAssignedSpec",
        c_get_equipment_set_assigned_spec,
    ),
    ("GetEquipmentSetForSpec", c_get_equipment_set_for_spec),
    ("AssignSpecToEquipmentSet", c_assign_spec_to_equipment_set),
    ("UnassignEquipmentSetSpec", c_unassign_equipment_set_spec),
    ("GetIgnoredSlots", c_get_ignored_slots),
    ("GetItemIDs", c_get_item_ids),
    ("GetItemLocations", c_get_item_locations),
    ("IgnoreSlotForSave", c_ignore_slot_for_save),
    ("UnignoreSlotForSave", c_unignore_slot_for_save),
    ("IsSlotIgnoredForSave", c_is_slot_ignored_for_save),
    ("ClearIgnoredSlotsForSave", c_clear_ignored_slots_for_save),
];

pub(super) fn register_c_equipment_set(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_EquipmentSet")?;
    for &(name, func) in C_EQUIPMENT_SET_METHODS {
        table_set_rust_fn_static(state, table_ref, name, func)?;
    }
    crate::c_api::equipment_set_locks::register_query(state)
}

// ── helpers ─────────────────────────────────────────────────────────

fn val_to_optional_string(state: &LuaState, val: Val) -> Option<String> {
    match val {
        Val::Nil => None,
        Val::Str(_) => val_to_string(state, val),
        Val::Num(n) => Some(format!("{}", n as i64)),
        _ => None,
    }
}

fn fire_event(state: &mut LuaState, event_name: &'static str, args: Vec<Val>) -> LuaResult<()> {
    for widget_id in get_event_listeners(state, event_name) {
        let Ok(frame) = frame_ref(state, widget_id) else {
            continue;
        };
        let event_val = create_string(state, event_name);
        let mut call_args = Vec::with_capacity(2 + args.len());
        call_args.push(frame);
        call_args.push(event_val);
        call_args.extend(args.iter().cloned());
        for handler in get_scripts_for_dispatch(state, widget_id, "OnEvent") {
            let _ = run_script_entry(state, &handler, |state, handler| {
                call_function_state(state, handler, &call_args)
            });
        }
    }
    Ok(())
}

#[derive(Default)]
struct SavedItems {
    ids: HashMap<i32, u32>,
    locations: HashMap<i32, i64>,
    identities: HashMap<i32, u64>,
}

fn snapshot_equipped_items(sim: &mut crate::lua_api::state::SimState) -> SavedItems {
    let mut saved = SavedItems::default();
    for (&slot, item) in &sim.player.equipped_items {
        saved.ids.insert(slot, item.item_id);
        saved.locations.insert(slot, i64::from(slot));
    }
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        for &slot in saved.ids.keys() {
            if let Some(identity) =
                super::item_equip::ensure_identity(sim, ItemSlot::Equipment(slot))
            {
                saved.identities.insert(slot, identity);
            }
        }
    }
    saved
}

fn apply_equipment_set(state: &mut LuaState, set_id: i32) -> LuaResult<bool> {
    let set = {
        let sim = borrow_state(state)?;
        let Some(set) = sim.equipment_manager.sets.iter().find(|s| s.id == set_id) else {
            return Ok(false);
        };
        set.clone()
    };

    if ACTIVE == ClientProfile::Retail {
        return retail_relocation::equip_owned_set(state, &set);
    }
    if ACTIVE == ClientProfile::Wrath {
        return wrath_relocation::equip_carried_set(state, &set);
    }
    let mut sim = borrow_state_mut(state)?;
    apply_saved_slots(&mut sim, &set);
    finish_set(&mut sim, set_id);
    Ok(true)
}

fn finish_set(sim: &mut SimState, set_id: i32) {
    // Forever (ui63b): applying a saved set must not clear supplied
    // dodge/parry/defense inputs, mirroring the equip path.
    #[cfg(feature = "client-wowforever")]
    sim.player
        .stats
        .recompute_preserving_defense_inputs(&sim.player.equipped_items, sim.player.class_index);
    #[cfg(not(feature = "client-wowforever"))]
    {
        sim.player.stats =
            CharacterStats::compute(&sim.player.equipped_items, sim.player.class_index);
    }
    sim.equipment_manager.last_used_set_id = Some(set_id);
}

fn apply_saved_slots(sim: &mut SimState, set: &EquipmentSet) {
    let slots_to_update: HashSet<i32> = sim
        .player
        .equipped_items
        .keys()
        .chain(set.item_ids.keys())
        .copied()
        .filter(|slot| !set.ignored_slots.contains(slot))
        .collect();
    for slot in slots_to_update {
        apply_saved_slot(sim, set, slot);
    }
}

fn apply_saved_slot(sim: &mut SimState, set: &EquipmentSet, slot: i32) {
    // Do not replace an unchanged saved owned copy with a template-only item.
    if set.item_identities.get(&slot).is_some_and(|id| {
        super::item_equip::identity_at(sim, ItemSlot::Equipment(slot)) == Some(*id)
    }) {
        return;
    }
    match set.item_ids.get(&slot) {
        Some(item_id) => {
            sim.player.equipped_items.insert(
                slot,
                EquippedItem {
                    item_id: *item_id,
                    enchant_id: 0,
                    gem_ids: [0; 3],
                    applied_transmog: None,
                    owned_identity: None,
                },
            );
        }
        None => {
            sim.player.equipped_items.remove(&slot);
        }
    }
}

// ── mutation surface ────────────────────────────────────────────────

fn c_create_equipment_set(state: &mut LuaState) -> LuaResult<u32> {
    let name = match val_to_string(state, stack_val(state, 1)) {
        Some(n) if !n.is_empty() => n,
        _ => return Ok(0),
    };
    let icon = val_to_optional_string(state, stack_val(state, 2)).unwrap_or_default();
    {
        let mut sim = borrow_state_mut(state)?;
        if sim
            .equipment_manager
            .sets
            .iter()
            .any(|set| set.name == name)
        {
            return Ok(0);
        }
        create_saved_set(&mut sim, name, icon);
    }
    fire_event(state, EQUIPMENT_SETS_CHANGED, Vec::new())?;
    Ok(0)
}

fn create_saved_set(sim: &mut crate::lua_api::state::SimState, name: String, icon: String) {
    let saved = snapshot_equipped_items(sim);
    let id = sim.equipment_manager.next_id;
    sim.equipment_manager.next_id += 1;
    sim.equipment_manager.sets.push(EquipmentSet {
        id,
        name,
        icon,
        spec_index: None,
        ignored_slots: HashSet::new(),
        item_locations: saved.locations,
        item_ids: saved.ids,
        item_identities: saved.identities,
    });
}

fn c_modify_equipment_set(state: &mut LuaState) -> LuaResult<u32> {
    let set_id = i32::from_stack(state, 1)?;
    let new_name = match val_to_string(state, stack_val(state, 2)) {
        Some(n) if !n.is_empty() => n,
        _ => return Ok(0),
    };
    let new_icon = val_to_optional_string(state, stack_val(state, 3));
    let mut changed = false;
    {
        let mut sim = borrow_state_mut(state)?;
        if let Some(set) = sim
            .equipment_manager
            .sets
            .iter_mut()
            .find(|s| s.id == set_id)
        {
            set.name = new_name;
            if let Some(icon) = new_icon {
                set.icon = icon;
            }
            changed = true;
        }
    }
    if changed {
        fire_event(state, EQUIPMENT_SETS_CHANGED, Vec::new())?;
    }
    Ok(0)
}

fn c_delete_equipment_set(state: &mut LuaState) -> LuaResult<u32> {
    let set_id = i32::from_stack(state, 1)?;
    let mut removed = false;
    {
        let mut sim = borrow_state_mut(state)?;
        let before = sim.equipment_manager.sets.len();
        sim.equipment_manager.sets.retain(|s| s.id != set_id);
        if sim.equipment_manager.sets.len() != before {
            removed = true;
            if sim.equipment_manager.last_used_set_id == Some(set_id) {
                sim.equipment_manager.last_used_set_id = None;
            }
        }
    }
    if removed {
        fire_event(state, EQUIPMENT_SETS_CHANGED, Vec::new())?;
    }
    Ok(0)
}

fn c_save_equipment_set(state: &mut LuaState) -> LuaResult<u32> {
    let set_id = i32::from_stack(state, 1)?;
    let icon = val_to_optional_string(state, stack_val(state, 2));
    let changed = update_saved_set(&mut *borrow_state_mut(state)?, set_id, icon);
    if changed {
        fire_event(state, EQUIPMENT_SETS_CHANGED, Vec::new())?;
    }
    Ok(0)
}

fn update_saved_set(
    sim: &mut crate::lua_api::state::SimState,
    id: i32,
    icon: Option<String>,
) -> bool {
    let saved = snapshot_equipped_items(sim);
    let pending_ignored = sim.equipment_manager.ignored_slots_pending_save.clone();
    let Some(set) = sim
        .equipment_manager
        .sets
        .iter_mut()
        .find(|set| set.id == id)
    else {
        return false;
    };
    set.item_ids = saved.ids;
    set.item_locations = saved.locations;
    set.item_identities = saved.identities;
    set.ignored_slots = pending_ignored;
    if let Some(icon) = icon {
        set.icon = icon;
    }
    true
}

fn c_use_equipment_set(state: &mut LuaState) -> LuaResult<u32> {
    let set_id = i32::from_stack(state, 1)?;
    let exists = use_equipment_set_by_id(state, set_id)?;
    state.push(Val::Bool(exists));
    Ok(1)
}

pub(crate) fn use_equipment_set_by_id(state: &mut LuaState, set_id: i32) -> LuaResult<bool> {
    let exists = apply_equipment_set(state, set_id)?;
    if exists {
        fire_event(state, EQUIPMENT_SWAP_PENDING, Vec::new())?;
        let set = swapped_set_value(state, set_id)?;
        fire_event(state, EQUIPMENT_SWAP_FINISHED, vec![Val::Bool(true), set])?;
        fire_event(state, EQUIPMENT_SETS_CHANGED, Vec::new())?;
    }
    Ok(exists)
}

/// `EQUIPMENT_SWAP_FINISHED` gives the set name on Wrath (PaperDollFrame.lua:2211) and the
/// set ID on other clients.
fn swapped_set_value(state: &mut LuaState, set_id: i32) -> LuaResult<Val> {
    if ACTIVE != ClientProfile::Wrath {
        return Ok(Val::Num(f64::from(set_id)));
    }
    let name = {
        let sim = borrow_state(state)?;
        let set = sim
            .equipment_manager
            .sets
            .iter()
            .find(|set| set.id == set_id);
        set.map(|set| set.name.clone())
    };
    Ok(name.map_or(Val::Nil, |name| create_string(state, &name)))
}

/// Retail installs cursor mode 12 (WM46, WM54); the wrapper's guards are
/// UNKNOWN, so any set ID is accepted. Other profiles keep the no-op.
fn c_pickup_equipment_set(state: &mut LuaState) -> LuaResult<u32> {
    let set_id = i32::from_stack(state, 1)?;
    if cursor_model::modeled() {
        cursor_model::place(state, CursorInfo::EquipmentSet { set_id })?;
    }
    Ok(0)
}

// ── read surface ────────────────────────────────────────────────────

fn c_can_use_equipment_sets(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}

fn c_get_equipment_set_id(state: &mut LuaState) -> LuaResult<u32> {
    let Some(name) = val_to_string(state, stack_val(state, 1)) else {
        return Ok(0);
    };
    let id = borrow_state(state)?
        .equipment_manager
        .sets
        .iter()
        .find(|s| s.name == name)
        .map(|s| s.id);
    match id {
        Some(id) => {
            state.push(Val::Num(id as f64));
            Ok(1)
        }
        None => Ok(0),
    }
}

fn c_get_equipment_set_ids(state: &mut LuaState) -> LuaResult<u32> {
    let ids: Vec<i32> = borrow_state(state)?
        .equipment_manager
        .sets
        .iter()
        .map(|s| s.id)
        .collect();
    let table = create_table(state);
    let Val::Table(table_ref) = table else {
        state.push(table);
        return Ok(1);
    };
    for (i, id) in ids.iter().enumerate() {
        table_set_num(state, table_ref, (i + 1) as f64, Val::Num(*id as f64));
    }
    state.push(table);
    Ok(1)
}

fn c_get_num_equipment_sets(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.equipment_manager.sets.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

// VERIFIED R88h218 (Forever), R88h243 (Retail): loss follows the saved
// instance, not the item template, and does not include saved empty slots.
#[derive(Default)]
pub(crate) struct SetAvailability {
    pub(crate) equipped: u32,
    pub(crate) in_bags: u32,
    pub(crate) lost_slots: BTreeSet<i32>,
    pub(crate) is_equipped: bool,
}

pub(crate) fn owned_set_availability(
    sim: &SimState,
    set: &EquipmentSet,
) -> Option<SetAvailability> {
    matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever)
        .then(|| classify_saved_instances(sim, set))
}

fn classify_saved_instances(sim: &SimState, set: &EquipmentSet) -> SetAvailability {
    let mut availability = SetAvailability::default();
    // INFERRED: an instance found in another equipment slot is still owned,
    // but not equipped in the saved configuration.
    let mut exact_slots = true;
    for (&slot, &id) in &set.item_ids {
        if id == 0 || set.ignored_slots.contains(&slot) {
            continue;
        }
        match saved_location(sim, set, slot) {
            Some(ItemSlot::Equipment(index)) => {
                availability.equipped += 1;
                exact_slots &= index == slot;
            }
            Some(ItemSlot::Bag(bag, _)) if (0..=4).contains(&bag) => availability.in_bags += 1,
            _ => {
                availability.lost_slots.insert(slot);
            }
        }
    }
    availability.is_equipped = exact_slots
        && availability.in_bags == 0
        && availability.lost_slots.is_empty()
        && current_slots_match(sim, set);
    availability
}

fn current_slots_match(sim: &SimState, set: &EquipmentSet) -> bool {
    sim.player
        .equipped_items
        .keys()
        .all(|slot| set.ignored_slots.contains(slot) || set.item_ids.contains_key(slot))
}

fn saved_location(sim: &SimState, set: &EquipmentSet, slot: i32) -> Option<ItemSlot> {
    let identity = *set.item_identities.get(&slot)?;
    super::item_equip::find_identity_slot(sim, identity)
}

struct EquipmentSetInfo {
    name: String,
    icon: String,
    id: i32,
    is_equipped: bool,
    num_items: i32,
    num_ignored: i32,
    num_equipped: i32,
    num_in_inventory: i32,
    num_lost: i32,
}

fn c_get_equipment_set_info(state: &mut LuaState) -> LuaResult<u32> {
    let set_id = i32::from_stack(state, 1)?;
    let Some(info) = find_equipment_set_info(state, set_id)? else {
        return Ok(0);
    };
    push_equipment_set_info(state, &info);
    Ok(9)
}

fn find_equipment_set_info(state: &LuaState, set_id: i32) -> LuaResult<Option<EquipmentSetInfo>> {
    let sim = borrow_state(state)?;
    Ok(sim
        .equipment_manager
        .sets
        .iter()
        .find(|s| s.id == set_id)
        .map(|set| equipment_info(&sim, set)))
}

fn equipment_info(sim: &SimState, set: &EquipmentSet) -> EquipmentSetInfo {
    let mut info = legacy_equipment_info(sim, set);
    if let Some(availability) = owned_set_availability(sim, set) {
        info.num_equipped = availability.equipped as i32;
        info.num_in_inventory = availability.in_bags as i32;
        info.num_lost = availability.lost_slots.len() as i32;
        info.num_items = info.num_equipped + info.num_in_inventory + info.num_lost;
        info.is_equipped = availability.is_equipped;
    }
    info
}

fn legacy_equipment_info(sim: &SimState, set: &EquipmentSet) -> EquipmentSetInfo {
    let is_equipped = sim.equipment_manager.last_used_set_id == Some(set.id);
    let num_items = set.item_ids.len() as i32;
    EquipmentSetInfo {
        name: set.name.clone(),
        icon: set.icon.clone(),
        id: set.id,
        is_equipped,
        num_items,
        num_ignored: set.ignored_slots.len() as i32,
        num_equipped: if is_equipped { num_items } else { 0 },
        num_in_inventory: num_items,
        num_lost: 0,
    }
}

fn push_equipment_set_info(state: &mut LuaState, info: &EquipmentSetInfo) {
    let name_val = create_string(state, &info.name);
    state.push(name_val);
    if let Ok(parsed) = info.icon.parse::<i64>() {
        state.push(Val::Num(parsed as f64));
    } else if info.icon.is_empty() {
        state.push(Val::Num(0.0));
    } else {
        let icon_val = create_string(state, &info.icon);
        state.push(icon_val);
    }
    state.push(Val::Num(info.id as f64));
    state.push(Val::Bool(info.is_equipped));
    state.push(Val::Num(info.num_items as f64));
    state.push(Val::Num(info.num_equipped as f64));
    state.push(Val::Num(info.num_in_inventory as f64));
    state.push(Val::Num(info.num_lost as f64));
    state.push(Val::Num(info.num_ignored as f64));
}

fn c_get_equipment_set_assigned_spec(state: &mut LuaState) -> LuaResult<u32> {
    let set_id = i32::from_stack(state, 1)?;
    let spec = borrow_state(state)?
        .equipment_manager
        .sets
        .iter()
        .find(|s| s.id == set_id)
        .and_then(|s| s.spec_index);
    match spec {
        Some(idx) => {
            state.push(Val::Num(idx as f64));
            Ok(1)
        }
        None => Ok(0),
    }
}

fn c_get_equipment_set_for_spec(state: &mut LuaState) -> LuaResult<u32> {
    let spec_index = i32::from_stack(state, 1)?;
    let id = borrow_state(state)?
        .equipment_manager
        .sets
        .iter()
        .find(|s| s.spec_index == Some(spec_index))
        .map(|s| s.id);
    match id {
        Some(id) => {
            state.push(Val::Num(id as f64));
            Ok(1)
        }
        None => Ok(0),
    }
}

fn c_assign_spec_to_equipment_set(state: &mut LuaState) -> LuaResult<u32> {
    let set_id = i32::from_stack(state, 1)?;
    let spec_index = i32::from_stack(state, 2)?;
    let mut changed = false;
    {
        let mut sim = borrow_state_mut(state)?;
        // Each spec can only own one set — clear conflicts first.
        for s in sim.equipment_manager.sets.iter_mut() {
            if s.id != set_id && s.spec_index == Some(spec_index) {
                s.spec_index = None;
                changed = true;
            }
        }
        if let Some(set) = sim
            .equipment_manager
            .sets
            .iter_mut()
            .find(|s| s.id == set_id)
            && set.spec_index != Some(spec_index)
        {
            set.spec_index = Some(spec_index);
            changed = true;
        }
    }
    if changed {
        fire_event(state, EQUIPMENT_SETS_CHANGED, Vec::new())?;
    }
    Ok(0)
}

fn c_unassign_equipment_set_spec(state: &mut LuaState) -> LuaResult<u32> {
    let set_id = i32::from_stack(state, 1)?;
    let mut changed = false;
    {
        let mut sim = borrow_state_mut(state)?;
        if let Some(set) = sim
            .equipment_manager
            .sets
            .iter_mut()
            .find(|s| s.id == set_id)
            && set.spec_index.take().is_some()
        {
            changed = true;
        }
    }
    if changed {
        fire_event(state, EQUIPMENT_SETS_CHANGED, Vec::new())?;
    }
    Ok(0)
}

fn c_get_ignored_slots(state: &mut LuaState) -> LuaResult<u32> {
    let set_id = i32::from_stack(state, 1)?;
    let slots: Option<HashSet<i32>> = {
        let sim = borrow_state(state)?;
        sim.equipment_manager
            .sets
            .iter()
            .find(|s| s.id == set_id)
            .map(|s| s.ignored_slots.clone())
    };
    let Some(slots) = slots else {
        return Ok(0);
    };
    let table = create_table(state);
    if let Val::Table(table_ref) = table {
        for slot in &slots {
            table_set_num(state, table_ref, *slot as f64, Val::Bool(true));
        }
    }
    state.push(table);
    Ok(1)
}

fn c_get_item_ids(state: &mut LuaState) -> LuaResult<u32> {
    let set_id = i32::from_stack(state, 1)?;
    let ids: Option<HashMap<i32, u32>> = {
        let sim = borrow_state(state)?;
        sim.equipment_manager
            .sets
            .iter()
            .find(|s| s.id == set_id)
            .map(|s| s.item_ids.clone())
    };
    let Some(ids) = ids else {
        return Ok(0);
    };
    let table = create_table(state);
    if let Val::Table(table_ref) = table {
        for (slot, item_id) in &ids {
            table_set_num(state, table_ref, *slot as f64, Val::Num(*item_id as f64));
        }
    }
    state.push(table);
    Ok(1)
}

fn c_get_item_locations(state: &mut LuaState) -> LuaResult<u32> {
    let set_id = i32::from_stack(state, 1)?;
    let locs: Option<HashMap<i32, i64>> = {
        let sim = borrow_state(state)?;
        sim.equipment_manager
            .sets
            .iter()
            .find(|s| s.id == set_id)
            .map(|s| s.item_locations.clone())
    };
    let Some(locs) = locs else {
        return Ok(0);
    };
    let table = create_table(state);
    if let Val::Table(table_ref) = table {
        for (slot, loc) in &locs {
            table_set_num(state, table_ref, *slot as f64, Val::Num(*loc as f64));
        }
    }
    state.push(table);
    Ok(1)
}

fn c_ignore_slot_for_save(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .equipment_manager
        .ignored_slots_pending_save
        .insert(slot);
    Ok(0)
}

fn c_unignore_slot_for_save(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .equipment_manager
        .ignored_slots_pending_save
        .remove(&slot);
    Ok(0)
}

fn c_is_slot_ignored_for_save(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let ignored = is_slot_pending_save_ignored(state, slot)?;
    state.push(Val::Bool(ignored));
    Ok(1)
}

fn is_slot_pending_save_ignored(state: &LuaState, slot: i32) -> LuaResult<bool> {
    Ok(borrow_state(state)?
        .equipment_manager
        .ignored_slots_pending_save
        .contains(&slot))
}

fn c_clear_ignored_slots_for_save(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .equipment_manager
        .ignored_slots_pending_save
        .clear();
    Ok(0)
}

//! The rune list, filters and counts of the engraving window, over the supplied catalog.
//! Callers: Blizzard_EngravingUI.lua and Vanilla/PaperDollFrame.lua. The shapes are
//! documented; the filter rules are INFERRED from those callers.
use std::collections::BTreeSet;

use super::super::c_tooltip_comparison::supported_slots;
use super::super::engraving_inputs::{EngravingData, EngravingInputs, EngravingRune};
use super::super::helpers::set_table_array;
use super::{encode_rune, push_optional_rune};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table, val_to_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val, runtime_error};

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    register_lists(state, ns)?;
    register_filters(state, ns)?;
    register_rune_queries(state, ns)
}

fn register_lists(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        ("GetRuneCategories", get_rune_categories as rilua::RustFn),
        ("GetRunesForCategory", get_runes_for_category),
        ("GetNumRunesKnown", get_num_runes_known),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    Ok(())
}

fn register_filters(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        ("AddCategoryFilter", add_category_filter as rilua::RustFn),
        ("ClearCategoryFilter", clear_category_filter),
        ("ClearAllCategoryFilters", clear_all_category_filters),
        ("HasCategoryFilter", has_category_filter),
        ("AddExclusiveCategoryFilter", add_exclusive_filter),
        ("ClearExclusiveCategoryFilter", clear_exclusive_filter),
        ("GetExclusiveCategoryFilter", get_exclusive_filter),
        ("EnableEquippedFilter", enable_equipped_filter),
        ("IsEquippedFilterEnabled", is_equipped_filter_enabled),
        ("SetSearchFilter", set_search_filter),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    Ok(())
}

fn register_rune_queries(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        ("IsKnownRuneSpell", is_known_rune_spell as rilua::RustFn),
        ("IsRuneEquipped", is_rune_equipped),
        ("IsEquipmentSlotEngravable", is_equipment_slot_engravable),
        ("GetRuneForEquipmentSlot", get_rune_for_equipment_slot),
        ("CastRune", cast_rune),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    Ok(())
}

/// The filter dropdown, the equipped filter and the search box.
fn passes_window_filters(inputs: &EngravingInputs, rune: &EngravingRune) -> bool {
    let search = inputs.search_filter.to_lowercase();
    inputs
        .exclusive_category_filter
        .is_none_or(|category| category == rune.data.equipment_slot)
        && (!inputs.equipped_filter || rune.equipped)
        && rune.data.name.to_lowercase().contains(&search)
}

/// A category is the InventoryType of its runes. A collapsed category stays in the
/// list, because its header is what expands it again.
fn categories(inputs: &EngravingInputs, should_filter: bool, owned_only: bool) -> BTreeSet<i32> {
    inputs
        .runes
        .iter()
        .filter(|rune| !owned_only || rune.known)
        .filter(|rune| !should_filter || passes_window_filters(inputs, rune))
        .map(|rune| rune.data.equipment_slot)
        .collect()
}

fn category_runes(inputs: &EngravingInputs, category: i32, owned: bool) -> Vec<EngravingData> {
    if inputs.category_filters.contains(&category) {
        return Vec::new();
    }
    inputs
        .runes
        .iter()
        .filter(|rune| rune.data.equipment_slot == category && (!owned || rune.known))
        .filter(|rune| passes_window_filters(inputs, rune))
        .map(|rune| rune.data.clone())
        .collect()
}

fn push_array(state: &mut LuaState, values: Vec<Val>) -> LuaResult<u32> {
    let array = create_table(state);
    for (index, value) in values.into_iter().enumerate() {
        set_table_array(state, array, index as i64 + 1, value);
    }
    state.push(array);
    Ok(1)
}

fn push_bool(state: &mut LuaState, value: bool) -> LuaResult<u32> {
    state.push(Val::Bool(value));
    Ok(1)
}

fn get_rune_categories(state: &mut LuaState) -> LuaResult<u32> {
    let should_filter = bool::from_stack(state, 1)?;
    let owned_only = bool::from_stack(state, 2)?;
    let list = categories(&borrow_state(state)?.engraving, should_filter, owned_only);
    let values = list.into_iter().map(|id| Val::Num(f64::from(id))).collect();
    push_array(state, values)
}

fn get_runes_for_category(state: &mut LuaState) -> LuaResult<u32> {
    let category = i32::from_stack(state, 1)?;
    let owned_only = bool::from_stack(state, 2)?;
    let runes = category_runes(&borrow_state(state)?.engraving, category, owned_only);
    let mut values = Vec::with_capacity(runes.len());
    for rune in &runes {
        values.push(encode_rune(state, rune));
    }
    push_array(state, values)
}

/// `known, max` of one InventoryType, or of the whole catalog.
fn get_num_runes_known(state: &mut LuaState) -> LuaResult<u32> {
    let category = match stack_val(state, 1) {
        Val::Nil => None,
        _ => Some(i32::from_stack(state, 1)?),
    };
    let (known, max) = {
        let sim = borrow_state(state)?;
        let runes = sim.engraving.runes.iter();
        let listed = runes.filter(|rune| category.is_none_or(|id| id == rune.data.equipment_slot));
        listed.fold((0u32, 0u32), |(known, max), rune| {
            (known + u32::from(rune.known), max + 1)
        })
    };
    state.push(Val::Num(f64::from(known)));
    state.push(Val::Num(f64::from(max)));
    Ok(2)
}

fn add_category_filter(state: &mut LuaState) -> LuaResult<u32> {
    let category = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .engraving
        .category_filters
        .insert(category);
    Ok(0)
}

fn clear_category_filter(state: &mut LuaState) -> LuaResult<u32> {
    let category = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .engraving
        .category_filters
        .remove(&category);
    Ok(0)
}

fn clear_all_category_filters(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.engraving.category_filters.clear();
    Ok(0)
}

fn has_category_filter(state: &mut LuaState) -> LuaResult<u32> {
    let category = i32::from_stack(state, 1)?;
    let collapsed = borrow_state(state)?
        .engraving
        .category_filters
        .contains(&category);
    push_bool(state, collapsed)
}

fn add_exclusive_filter(state: &mut LuaState) -> LuaResult<u32> {
    let category = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?.engraving.exclusive_category_filter = Some(category);
    Ok(0)
}

fn clear_exclusive_filter(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.engraving.exclusive_category_filter = None;
    Ok(0)
}

fn get_exclusive_filter(state: &mut LuaState) -> LuaResult<u32> {
    let category = borrow_state(state)?.engraving.exclusive_category_filter;
    state.push(category.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

fn enable_equipped_filter(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.engraving.equipped_filter = enabled;
    Ok(0)
}

fn is_equipped_filter_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.engraving.equipped_filter;
    push_bool(state, enabled)
}

fn set_search_filter(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    let text = val_to_string(state, value)
        .ok_or_else(|| runtime_error("C_Engraving.SetSearchFilter: expected a string"))?;
    borrow_state_mut(state)?.engraving.search_filter = text;
    Ok(0)
}

fn is_known_rune_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell = i32::from_stack(state, 1)?;
    let known = borrow_state(state)?
        .engraving
        .runes
        .iter()
        .any(|rune| rune.known && rune.data.learned_ability_spell_ids.contains(&spell));
    push_bool(state, known)
}

fn is_rune_equipped(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let equipped = borrow_state(state)?
        .engraving
        .runes
        .iter()
        .any(|rune| rune.equipped && rune.data.skill_line_ability_id == id);
    push_bool(state, equipped)
}

/// The inventory slots that the item of a bag slot goes on.
fn bag_item_slots(sim: &SimState, bag_slot: (i32, i32)) -> &'static [i32] {
    sim.bag_items
        .get(&bag_slot)
        .and_then(|item| crate::items::get_item(item.item_id))
        .map_or(&[], |item| supported_slots(item.inventory_type))
}

/// INFERRED, as for an equipment slot: the catalog has a rune for the item of the bag slot.
pub(super) fn bag_item_is_engravable(sim: &SimState, bag_slot: (i32, i32)) -> bool {
    let fits = |slot: &i32| {
        let mut runes = sim.engraving.runes.iter();
        runes.any(|rune| fits_slot(&rune.data, *slot))
    };
    bag_item_slots(sim, bag_slot).iter().any(fits)
}

/// Whether the current rune cast goes on the item of the bag slot. INFERRED.
pub(super) fn bag_item_takes_current_rune(sim: &SimState, bag_slot: (i32, i32)) -> bool {
    let Some(Some(current)) = &sim.engraving.current_rune else {
        return false;
    };
    let mut slots = bag_item_slots(sim, bag_slot).iter();
    slots.any(|slot| fits_slot(current, *slot))
}

/// Whether a rune of this InventoryType goes on the inventory slot.
fn fits_slot(rune: &EngravingData, slot: i32) -> bool {
    u8::try_from(rune.equipment_slot)
        .is_ok_and(|inventory_type| supported_slots(inventory_type).contains(&slot))
}

/// INFERRED: a slot is engravable when the catalog has a rune for it.
fn is_equipment_slot_engravable(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let engravable = borrow_state(state)?
        .engraving
        .runes
        .iter()
        .any(|rune| fits_slot(&rune.data, slot));
    push_bool(state, engravable)
}

fn get_rune_for_equipment_slot(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let rune = borrow_state(state)?
        .engraving
        .runes
        .iter()
        .find(|rune| rune.equipped && fits_slot(&rune.data, slot))
        .map(|rune| rune.data.clone());
    push_optional_rune(state, rune.as_ref())
}

/// Starts rune targeting for a known rune. Applying it to an item is not modeled.
fn cast_rune(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    {
        let inputs = &mut borrow_state_mut(state)?.engraving;
        let Some(rune) = inputs
            .runes
            .iter()
            .find(|rune| rune.known && rune.data.skill_line_ability_id == id)
        else {
            return Ok(0);
        };
        inputs.current_rune = Some(Some(rune.data.clone()));
    }
    dispatch_event_now(
        state,
        "ENGRAVING_TARGETING_MODE_CHANGED",
        &[Val::Bool(true)],
    )?;
    Ok(0)
}

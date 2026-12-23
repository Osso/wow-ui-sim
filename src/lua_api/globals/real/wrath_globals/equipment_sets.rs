//! Equipment manager of the Wrath character pane, over the `C_EquipmentSet` model.
//! Wrath names a set by its name or list index; the model uses an ID.

use super::{Aliases, Functions, flag};
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::globals::real::wrath_spellbook::macro_icons;
use crate::lua_api::methods::{
    borrow_state, call_function_state, create_string, create_table, table_get, table_set_num,
    val_to_string,
};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::{CursorInfo, EquipmentSet};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(super) const FUNCTIONS: Functions = &[
    ("DeleteEquipmentSet", delete_equipment_set),
    ("EquipmentSetContainsLockedItems", contains_locked_items),
    ("GetEquipmentSetInfo", get_equipment_set_info),
    ("GetEquipmentSetInfoByName", get_equipment_set_info_by_name),
    ("GetEquipmentSetItemIDs", get_equipment_set_item_ids),
    ("GetMacroIconInfo", get_macro_icon_info),
    ("GetNumMacroIcons", get_num_macro_icons),
    ("HasWandEquipped", has_wand_equipped),
    ("PickupEquipmentSet", pickup_equipment_set),
    ("PickupEquipmentSetByName", pickup_equipment_set),
    ("SaveEquipmentSet", save_equipment_set),
    ("UseEquipmentSet", use_equipment_set),
];

pub(super) const ALIASES: Aliases = &[
    (
        "CanUseEquipmentSets",
        "C_EquipmentSet",
        "CanUseEquipmentSets",
    ),
    (
        "EquipmentManagerClearIgnoredSlotsForSave",
        "C_EquipmentSet",
        "ClearIgnoredSlotsForSave",
    ),
    (
        "EquipmentManagerIgnoreSlotForSave",
        "C_EquipmentSet",
        "IgnoreSlotForSave",
    ),
    (
        "EquipmentManagerUnignoreSlotForSave",
        "C_EquipmentSet",
        "UnignoreSlotForSave",
    ),
    (
        "GetNumEquipmentSets",
        "C_EquipmentSet",
        "GetNumEquipmentSets",
    ),
];

/// Values of `EQUIPMENT_SET_EMPTY_SLOT` and `EQUIPMENT_SET_IGNORED_SLOT` in Constants.lua.
const EMPTY_SLOT: f64 = 0.0;
const IGNORED_SLOT: f64 = 1.0;
const LAST_EQUIPPED_SLOT: i32 = 19;
const RANGED_SLOT: i32 = 18;
const WEAPON_CLASS: u8 = 2;
const WAND_SUBCLASS: u8 = 19;

/// The set that the first argument names, by name or by list index.
fn set_argument(state: &LuaState) -> LuaResult<Option<EquipmentSet>> {
    let argument = stack_val(state, 1);
    let sim = borrow_state(state)?;
    let sets = &sim.equipment_manager.sets;
    Ok(match argument {
        Val::Num(index) => (index as usize)
            .checked_sub(1)
            .and_then(|index| sets.get(index))
            .cloned(),
        _ => val_to_string(state, argument)
            .and_then(|name| sets.iter().find(|set| set.name == name))
            .cloned(),
    })
}

fn call_set_function(state: &mut LuaState, member: &str, arguments: &[Val]) -> LuaResult<Val> {
    let namespace = LuaApiMut::get_global_val(state, "C_EquipmentSet");
    let function = table_get(state, namespace, member);
    call_function_state(state, function, arguments)
}

/// `name, icon`.
fn get_equipment_set_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(set) = set_argument(state)? else {
        return Ok(0);
    };
    let name = create_string(state, &set.name);
    state.push(name);
    push_icon(state, &set.icon);
    Ok(2)
}

/// `icon`. The caller only tests if the set exists.
fn get_equipment_set_info_by_name(state: &mut LuaState) -> LuaResult<u32> {
    let Some(set) = set_argument(state)? else {
        return Ok(0);
    };
    push_icon(state, &set.icon);
    Ok(1)
}

fn push_icon(state: &mut LuaState, icon: &str) {
    let icon = match icon.parse::<f64>() {
        Ok(file_id) => Val::Num(file_id),
        Err(_) if icon.is_empty() => {
            create_string(state, "Interface\\Icons\\INV_Misc_QuestionMark")
        }
        Err(_) => create_string(state, icon),
    };
    state.push(icon);
}

/// Table of item IDs for slots 1 to 19.
fn get_equipment_set_item_ids(state: &mut LuaState) -> LuaResult<u32> {
    let Some(set) = set_argument(state)? else {
        return Ok(0);
    };
    let result = create_table(state);
    let Val::Table(table) = result else {
        return Ok(0);
    };
    for slot in 1..=LAST_EQUIPPED_SLOT {
        let value = if set.ignored_slots.contains(&slot) {
            IGNORED_SLOT
        } else {
            set.item_ids
                .get(&slot)
                .map_or(EMPTY_SLOT, |&item| f64::from(item))
        };
        table_set_num(state, table, f64::from(slot), Val::Num(value));
    }
    state.push(result);
    Ok(1)
}

/// `SaveEquipmentSet(name, iconIndex)`: create the set or replace its items.
fn save_equipment_set(state: &mut LuaState) -> LuaResult<u32> {
    let icon = icon_argument(state)?;
    if set_argument(state)?.is_none() {
        let name = stack_val(state, 1);
        call_set_function(state, "CreateEquipmentSet", &[name, icon])?;
    }
    if let Some(set) = set_argument(state)? {
        let id = Val::Num(f64::from(set.id));
        call_set_function(state, "SaveEquipmentSet", &[id, icon])?;
    }
    Ok(0)
}

/// A positive index is a macro icon. A negative index is the item in that slot
/// (`GetEquipmentSetIconInfo`, PaperDollFrame.lua:2463).
fn icon_argument(state: &mut LuaState) -> LuaResult<Val> {
    let Val::Num(index) = stack_val(state, 2) else {
        return Ok(Val::Nil);
    };
    if index < 0.0 {
        let function = LuaApiMut::get_global_val(state, "GetInventoryItemTexture");
        let unit = create_string(state, "player");
        return call_function_state(state, function, &[unit, Val::Num(-index)]);
    }
    Ok(macro_icon(state, index))
}

fn macro_icon(state: &mut LuaState, index: f64) -> Val {
    let icon = (index as usize)
        .checked_sub(1)
        .and_then(|index| macro_icons().get(index));
    icon.map_or(Val::Nil, |icon| create_string(state, icon))
}

fn get_num_macro_icons(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(macro_icons().len() as f64));
    Ok(1)
}

fn get_macro_icon_info(state: &mut LuaState) -> LuaResult<u32> {
    let icon = match stack_val(state, 1) {
        Val::Num(index) => macro_icon(state, index),
        _ => Val::Nil,
    };
    state.push(icon);
    Ok(1)
}

fn delete_equipment_set(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(set) = set_argument(state)? {
        call_set_function(state, "DeleteEquipmentSet", &[Val::Num(f64::from(set.id))])?;
    }
    Ok(0)
}

fn use_equipment_set(state: &mut LuaState) -> LuaResult<u32> {
    let Some(set) = set_argument(state)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    call_set_function(state, "UseEquipmentSet", &[Val::Num(f64::from(set.id))])?;
    state.push(Val::Num(1.0));
    Ok(1)
}

/// An item is locked while it is on the cursor.
fn contains_locked_items(state: &mut LuaState) -> LuaResult<u32> {
    let set = set_argument(state)?;
    let locked = match (&borrow_state(state)?.cursor_item, set) {
        (Some(CursorInfo::Item { item_id, .. }), Some(set)) => {
            set.item_ids.values().any(|saved| saved == item_id)
        }
        _ => false,
    };
    state.push(flag(locked));
    Ok(1)
}

fn pickup_equipment_set(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(set) = set_argument(state)? {
        cursor_model::place(state, CursorInfo::EquipmentSet { set_id: set.id })?;
    }
    Ok(0)
}

fn has_wand_equipped(state: &mut LuaState) -> LuaResult<u32> {
    let equipped = is_wand_equipped(&borrow_state(state)?);
    state.push(flag(equipped));
    Ok(1)
}

fn is_wand_equipped(sim: &SimState) -> bool {
    let ranged = sim.player.equipped_items.get(&RANGED_SLOT);
    ranged
        .and_then(|equipped| crate::items::get_item(equipped.item_id))
        .is_some_and(|item| {
            item.item_class == Some(WEAPON_CLASS) && item.item_subclass == Some(WAND_SUBCLASS)
        })
}

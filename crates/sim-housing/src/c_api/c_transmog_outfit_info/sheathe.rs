//! Host-supplied appearance choices and pending sheathe edits on the viewed outfit.

use crate::c_api::transmog_availability::stops_outfit_actions;
use std::collections::HashSet;

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

// TransmogSharedDocumentation.lua:113. R88h138 distinguishes this key from type 1.
const APPEARANCE: i32 = 0;
// TransmogOutfitConstantsDocumentation.lua:209–212 (Default through Hide).
const CATEGORIES: std::ops::RangeInclusive<i32> = 0..=3;
const CATEGORY_ERROR: &str = "expected a valid TransmogOutfitSlotOptionSheatheCategory";

pub(crate) use crate::lua_api::state_types::data::transmog_outfit_model::SheatheChoice;

// Retail/PTR/Forever TransmogOutfitInfoDocumentation.lua:141–154,744–753.
pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        ns,
        "GetAllTransmogOutfitOptionSheatheCategoryInfo",
        get_choices,
    )?;
    table_set_rust_fn_static(
        state,
        ns,
        "SetPendingTransmogSheatheCategory",
        set_pending_category,
    )
}

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetTransmogSheatheCategories", supply_choices)
}

fn supply_choices(state: &mut LuaState) -> LuaResult<u32> {
    let id = i64::from_stack(state, 1)?;
    let json = String::from_stack(state, 2)?;
    let rows: Vec<SheatheChoice> = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("SetTransmogSheatheCategories: {error}")))?;
    let mut ids = HashSet::new();
    let invalid = rows.iter().any(|row| {
        !CATEGORIES.contains(&row.sheathe_category)
            || row.category_name.trim().is_empty()
            || !ids.insert(row.sheathe_category)
    });
    if id <= 0 || invalid {
        return Err(runtime_error(
            "SetTransmogSheatheCategories: expected positive appearance ID and distinct named categories",
        ));
    }
    let catalog = &mut borrow_state_mut(state)?.transmog_outfits.sheathe_choices;
    if rows.is_empty() {
        catalog.remove(&id);
    } else {
        catalog.insert(id, rows);
    }
    Ok(0)
}

fn get_choices(state: &mut LuaState) -> LuaResult<u32> {
    let id = i64::from_stack(state, 1)?;
    let rows = borrow_state(state)?
        .transmog_outfits
        .sheathe_choices
        .get(&id)
        .cloned();
    // INFERRED (R88h144): the documented may-return-nothing form represents a miss.
    let Some(rows) = rows else { return Ok(0) };
    let array = create_table(state);
    for (index, choice) in rows.iter().enumerate() {
        let row = create_table(state);
        table_set(
            state,
            row,
            "sheatheCategory",
            Val::Num(choice.sheathe_category.into()),
        );
        let name = create_string(state, &choice.category_name);
        table_set(state, row, "categoryName", name);
        crate::c_api::helpers::set_table_array(state, array, index as i64 + 1, row);
    }
    state.push(array);
    Ok(1)
}

fn set_pending_category(state: &mut LuaState) -> LuaResult<u32> {
    if stops_outfit_actions(state)? {
        return Ok(0);
    }
    let slot = i32::from_stack(state, 1)?;
    let option = i32::from_stack(state, 2)?;
    let key = super::pending::validate_slot_key((slot, APPEARANCE, option))?;
    let category = i32::from_stack(state, 3)?;
    if !CATEGORIES.contains(&category) {
        return Err(runtime_error(CATEGORY_ERROR));
    }
    if stage_category(state, key, category)? {
        dispatch_event_now(state, "VIEWED_TRANSMOG_OUTFIT_SLOT_REFRESH", &[])?;
    }
    Ok(0)
}

fn stage_category(state: &LuaState, key: super::model::SlotKey, category: i32) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let outfits = &sim.transmog_outfits;
    let viewed = outfits
        .pending_slots
        .get(&key)
        .or_else(|| sim.viewed_outfit_slots.get(&key));
    let Some(viewed) = viewed else {
        return Ok(false);
    };
    let allowed = outfits
        .sheathe_choices
        .get(&viewed.transmog_id)
        .is_some_and(|rows| {
            rows.iter()
                .any(|choice| choice.sheathe_category == category)
        });
    if !allowed || viewed.sheathe_category == category {
        return Ok(false);
    }
    let mut edit = viewed.clone();
    edit.has_pending = true;
    edit.sheathe_category = category;
    sim.transmog_outfits.pending_slots.insert(key, edit);
    Ok(true)
}

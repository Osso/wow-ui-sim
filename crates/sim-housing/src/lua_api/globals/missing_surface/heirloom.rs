//! `C_Heirloom` probe surface backed by `WorldState.heirlooms` and
//! `WorldState.collected_heirlooms`.
//!
//! Migrates the heirloom collection API off `NAMESPACE_NIL_STUBS`:
//!
//! - `C_Heirloom.GetHeirloomInfo(itemID)` — returns the 10-value
//!   retail tuple (`name, itemEquipLoc, isPvP, itemTexture,
//!   upgradeLevel, source, searchFiltered, effectiveLevel, minLevel,
//!   maxLevel`). Reads `WorldState.heirlooms` for matching `itemID`.
//! - `C_Heirloom.GetHeirloomItemIDFromDisplayedIndex(index)` — returns
//!   the itemID at a 1-based display index, or `0` out of range.
//!
//! The stub list misspelled the index method as
//! `GetHeirloomItemIDFromDisplayedSlot` — that name is unused by the
//! Blizzard collection UI (confirmed via
//! `Blizzard_HeirloomCollection.lua:276`). Dropping the dead entry
//! and registering the real API instead.
//!
//! `itemEquipLoc` is returned as a string (`"INVTYPE_HEAD"`) even
//! though `apis.yaml` claims `number` — the collection UI feeds the
//! value to `GetHeirloomCategoryFromInvType(invType)` which string-
//! compares it against `"INVTYPE_*"` constants.

use super::ensure_namespace;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

pub fn register_heirloom_item_mutation_fns(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "CreateHeirloom",
        crate::c_api::c_heirloom::create_heirloom,
    )
}

pub fn register_heirloom_status_query_fns(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "PlayerHasHeirloom",
        c_heirloom_player_has_heirloom,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetHeirloomLink",
        c_heirloom_get_heirloom_link,
    )
}

pub fn register_heirloom_collection_filter_fns(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetCollectedHeirloomFilter",
        c_heirloom_get_collected_filter,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "SetCollectedHeirloomFilter",
        c_heirloom_set_collected_filter,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetUncollectedHeirloomFilter",
        c_heirloom_get_uncollected_filter,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "SetUncollectedHeirloomFilter",
        c_heirloom_set_uncollected_filter,
    )
}

pub fn register_heirloom_source_filter_fns(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetHeirloomSourceFilter",
        c_heirloom_get_source_filter,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "SetHeirloomSourceFilter",
        c_heirloom_set_source_filter,
    )
}

pub fn register_heirloom_info_fns(state: &mut LuaState) -> LuaResult<()> {
    let info_ref = ensure_namespace(state, "C_HeirloomInfo")?;
    if crate::c_api::c_heirloom::filters::applies() {
        crate::c_api::c_heirloom::filters::register_info(state, info_ref)?;
    } else {
        register_classic_info_filters(state, info_ref)?;
    }
    crate::c_api::collections_availability::register_heirlooms_available(state, info_ref)
}

fn register_classic_info_filters(state: &mut LuaState, info_ref: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        info_ref,
        "IsHeirloomSourceValid",
        c_heirloom_info_is_source_valid,
    )?;
    table_set_rust_fn_static(
        state,
        info_ref,
        "SetAllSourceFilters",
        c_heirloom_info_set_all_source_filters,
    )?;
    table_set_rust_fn_static(
        state,
        info_ref,
        "SetDefaultFilters",
        c_heirloom_info_set_default_filters,
    )
}

pub fn heirloom_is_collected(sim: &SimState, item_id: u32) -> bool {
    sim.world.collected_heirlooms.contains(&item_id)
}

pub fn c_heirloom_get_heirloom_info(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let entry = {
        let sim = borrow_state(state)?;
        sim.world
            .heirlooms
            .iter()
            .find(|h| h.item_id == item_id)
            .cloned()
    };
    let Some(h) = entry else {
        state.push(Val::Nil);
        return Ok(1);
    };

    let name = create_string(state, &h.name);
    let equip_loc = create_string(state, &h.equip_loc);
    let source = create_string(state, &h.source);
    state.push(name);
    state.push(equip_loc);
    state.push(Val::Bool(false));
    state.push(Val::Num(h.icon as f64));
    state.push(Val::Num(h.upgrade_level as f64));
    state.push(source);
    state.push(Val::Bool(false));
    state.push(Val::Num(h.max_level as f64));
    state.push(Val::Num(h.min_level as f64));
    state.push(Val::Num(h.max_level as f64));
    Ok(10)
}

pub fn c_heirloom_get_num_heirlooms(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.world.heirlooms.len() as i32;
    state.push(Val::Num(count as f64));
    Ok(1)
}

pub fn c_heirloom_get_num_known_heirlooms(state: &mut LuaState) -> LuaResult<u32> {
    let count = {
        let sim = borrow_state(state)?;
        sim.world
            .heirlooms
            .iter()
            .filter(|heirloom| heirloom_is_collected(&sim, heirloom.item_id))
            .count() as i32
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn c_heirloom_player_has_heirloom(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let has = {
        let sim = borrow_state(state)?;
        heirloom_is_collected(&sim, item_id)
    };
    state.push(Val::Bool(has));
    Ok(1)
}

fn c_heirloom_get_heirloom_link(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let link = borrow_state(state).ok().and_then(|sim| {
        sim.world
            .heirlooms
            .iter()
            .find(|heirloom| heirloom.item_id == item_id)
            .map(|heirloom| {
                format!(
                    "|cff00ccff|Hitem:{}::::::::80:::::|h[{}]|h|r",
                    heirloom.item_id, heirloom.name
                )
            })
    });
    match link {
        Some(link) => {
            let lua_link = create_string(state, &link);
            state.push(lua_link);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn c_heirloom_get_collected_filter(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}

fn c_heirloom_set_collected_filter(state: &mut LuaState) -> LuaResult<u32> {
    let _enabled = bool::from_stack(state, 1)?;
    Ok(0)
}

fn c_heirloom_get_uncollected_filter(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}

fn c_heirloom_set_uncollected_filter(state: &mut LuaState) -> LuaResult<u32> {
    let _enabled = bool::from_stack(state, 1)?;
    Ok(0)
}

fn c_heirloom_get_source_filter(state: &mut LuaState) -> LuaResult<u32> {
    let _source = i32::from_stack(state, 1)?;
    state.push(Val::Bool(true));
    Ok(1)
}

fn c_heirloom_set_source_filter(state: &mut LuaState) -> LuaResult<u32> {
    let _source = i32::from_stack(state, 1)?;
    let _enabled = bool::from_stack(state, 2)?;
    Ok(0)
}

fn c_heirloom_info_is_source_valid(state: &mut LuaState) -> LuaResult<u32> {
    let _source = i32::from_stack(state, 1)?;
    state.push(Val::Bool(false));
    Ok(1)
}

fn c_heirloom_info_set_all_source_filters(state: &mut LuaState) -> LuaResult<u32> {
    let _enabled = bool::from_stack(state, 1)?;
    Ok(0)
}

fn c_heirloom_info_set_default_filters(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

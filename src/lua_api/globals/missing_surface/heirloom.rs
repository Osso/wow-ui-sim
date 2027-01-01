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
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
use sim_housing::lua_api::globals::missing_surface::heirloom::c_heirloom_get_heirloom_info;
use sim_housing::lua_api::globals::missing_surface::heirloom::c_heirloom_get_num_heirlooms;
use sim_housing::lua_api::globals::missing_surface::heirloom::c_heirloom_get_num_known_heirlooms;
use sim_housing::lua_api::globals::missing_surface::heirloom::heirloom_is_collected;
use sim_housing::lua_api::globals::missing_surface::heirloom::register_heirloom_collection_filter_fns;
use sim_housing::lua_api::globals::missing_surface::heirloom::register_heirloom_info_fns;
use sim_housing::lua_api::globals::missing_surface::heirloom::register_heirloom_item_mutation_fns;
use sim_housing::lua_api::globals::missing_surface::heirloom::register_heirloom_source_filter_fns;
use sim_housing::lua_api::globals::missing_surface::heirloom::register_heirloom_status_query_fns;

pub(super) fn register_heirloom_surface(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_Heirloom")?;
    register_heirloom_item_fns(state, table_ref)?;
    register_heirloom_filter_fns(state, table_ref)?;
    register_heirloom_info_fns(state)
}

fn register_heirloom_item_fns(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    register_heirloom_item_mutation_fns(state, table_ref)?;
    register_heirloom_item_query_fns(state, table_ref)
}

fn register_heirloom_item_query_fns(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_heirloom_info_query_fns(state, table_ref)?;
    register_heirloom_count_query_fns(state, table_ref)?;
    register_heirloom_status_query_fns(state, table_ref)
}

fn register_heirloom_info_query_fns(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetHeirloomInfo",
        c_heirloom_get_heirloom_info,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetHeirloomItemIDFromDisplayedIndex",
        c_heirloom_get_item_id_from_displayed_index,
    )
}

fn register_heirloom_count_query_fns(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetNumHeirlooms",
        c_heirloom_get_num_heirlooms,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetNumKnownHeirlooms",
        c_heirloom_get_num_known_heirlooms,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetNumDisplayedHeirlooms",
        c_heirloom_get_num_displayed_heirlooms,
    )
}

fn register_heirloom_filter_fns(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    if crate::c_api::c_heirloom::filters::applies() {
        crate::c_api::c_heirloom::filters::register_legacy(state, table_ref)?;
    } else {
        register_heirloom_collection_filter_fns(state, table_ref)?;
        register_heirloom_source_filter_fns(state, table_ref)?;
    }
    register_heirloom_class_filter_fns(state, table_ref)
}

fn register_heirloom_class_filter_fns(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    crate::c_api::c_heirloom::register(state, table_ref)
}

fn c_heirloom_get_item_id_from_displayed_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let item_id = usize::try_from(index.saturating_sub(1))
        .ok()
        .and_then(|idx| {
            let host = borrow_state(state).ok()?;
            displayed_heirloom_ids(&host).nth(idx)
        });
    match item_id {
        Some(id) => state.push(Val::Num(id as f64)),
        None => state.push(Val::Num(0.0)),
    }
    Ok(1)
}

fn c_heirloom_get_num_displayed_heirlooms(state: &mut LuaState) -> LuaResult<u32> {
    let count = displayed_heirloom_ids(&*borrow_state(state)?).count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn displayed_heirloom_ids(host: &SimState) -> impl Iterator<Item = u32> + '_ {
    host.world
        .heirlooms
        .iter()
        .filter(|row| {
            if !crate::c_api::c_heirloom::filters::applies() {
                return true;
            }
            let id = row.item_id;
            let filters = &host.heirloom_filters;
            filters.matches_name(&row.name)
                && filters.displays(id, heirloom_is_collected(host, id))
                && crate::c_api::item_spell::item_spec::matches_collection_filter(
                    host,
                    id,
                    host.heirloom_class_filter,
                    host.heirloom_spec_filter,
                )
        })
        .map(|row| row.item_id)
}

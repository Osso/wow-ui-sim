//! Queries of the full heirloom list, which the filters do not change.
//! VERIFIED on Mists (answer 345, part 6). The order is INFERRED on Retail, PTR and Forever.
//! Contract: docs/specs/heirloom-filters.md.

use crate::c_api::helpers::set_table_array;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::items::item_kind;
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use crate::lua_api::methods::{borrow_state, create_table};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

const ARMOR: u8 = 4;

pub fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, table, "GetHeirloomItemIDs", get_item_ids)?;
    table_set_rust_fn_static(state, table, "ShouldShowHeirloomHelp", should_show_help)?;
    if ACTIVE == ClientProfile::Mists {
        table_set_rust_fn_static(state, table, "IsHeirloomSourceValid", is_source_valid)?;
    }
    Ok(())
}

fn get_item_ids(state: &mut LuaState) -> LuaResult<u32> {
    let ids = sorted_item_ids(&*borrow_state(state)?);
    let table = create_table(state);
    for (index, id) in (1_i64..).zip(ids) {
        set_table_array(state, table, index, Val::Num(f64::from(id)));
    }
    state.push(table);
    Ok(1)
}

/// Item class; subclass, for armor the heavier first; name by its bytes.
fn sorted_item_ids(sim: &SimState) -> Vec<u32> {
    let mut heirlooms: Vec<_> = sim.world.heirlooms.iter().collect();
    heirlooms.sort_by_key(|heirloom| {
        let kind = item_kind(heirloom.item_id).map(|kind| match kind.class {
            ARMOR => (ARMOR, 12 - i32::from(kind.subclass)),
            class => (class, i32::from(kind.subclass)),
        });
        // An item without a row goes to the end.
        (kind.is_none(), kind, heirloom.name.as_str())
    });
    heirlooms.iter().map(|heirloom| heirloom.item_id).collect()
}

/// True if the player owns a heirloom of the list.
fn should_show_help(state: &mut LuaState) -> LuaResult<u32> {
    let owns_one = {
        let sim = borrow_state(state)?;
        let world = &sim.world;
        let mut heirlooms = world.heirlooms.iter();
        heirlooms.any(|heirloom| world.collected_heirlooms.contains(&heirloom.item_id))
    };
    state.push(Val::Bool(owns_one));
    Ok(1)
}

fn is_source_valid(state: &mut LuaState) -> LuaResult<u32> {
    let source = coerce_number(state, stack_val(state, 1))
        .filter(|source| *source >= 1.0)
        .ok_or_else(|| plain_usage_error(state, "Usage: IsHeirloomSourceValid(source)"))?;
    let valid = {
        let sim = borrow_state(state)?;
        let mut heirlooms = sim.world.heirlooms.iter();
        heirlooms
            .any(|heirloom| sim.heirloom_filters.source(heirloom.item_id) == Some(source as i32))
    };
    state.push(Val::Bool(valid));
    Ok(1)
}

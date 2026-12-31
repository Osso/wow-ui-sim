//! Level bands and city classification of maps.
//!
//! Mists, Era and Anniversary take the player levels from `UiMap.LevelRangeMin` and
//! `LevelRangeMax` of their own table. INFERRED (R88h122): on the other clients the levels
//! are supplied map metadata; the DB2 join and native missing-map behavior are UNKNOWN.
//! City classification uses UIMapFlag.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

// VERIFIED: MapConstantsDocumentation.lua:60 in both profiles.
const CITY_MAP_FLAG: i32 = 1_048_576;

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(state, namespace, "IsCityMap", is_city_map)?;
    }
    table_set_rust_fn_static(state, namespace, "GetMapLevels", get_levels)
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetMapLevels", set_levels)?
        .set_function("SetMapFlags", set_flags)
}

fn get_levels(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let levels = borrow_state(state)?
        .maps
        .get(&id)
        .and_then(|map| map.levels);
    let Some(levels) = levels else { return Ok(0) };
    for level in levels {
        state.push(Val::Num(f64::from(level)));
    }
    Ok(4)
}

fn set_levels(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let levels = [
        u32::from_stack(state, 2)?,
        u32::from_stack(state, 3)?,
        u32::from_stack(state, 4)?,
        u32::from_stack(state, 5)?,
    ];
    if levels[0] > levels[1] || levels[2] > levels[3] {
        return Err(runtime_error("SetMapLevels: minimum exceeds maximum"));
    }
    let mut sim = borrow_state_mut(state)?;
    let map = sim
        .maps
        .get_mut(&id)
        .ok_or_else(|| runtime_error("SetMapLevels: unknown map"))?;
    map.levels = Some(levels);
    Ok(0)
}

fn is_city_map(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let flags =
        super::map_info_source(&borrow_state(state)?.maps, id).map_or(0, |source| source.flags());
    state.push(Val::Bool(flags & CITY_MAP_FLAG != 0));
    Ok(1)
}

fn set_flags(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let flags = i32::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let map = sim
        .maps
        .get_mut(&id)
        .ok_or_else(|| runtime_error("SetMapFlags: unknown map"))?;
    map.flags = flags;
    Ok(0)
}

#[test]
fn map_levels_and_city_flags_follow_map_records() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local a, b = 947, C_Map.GetMapInfo(1436) and 1436 or 1
        A_Admin.SetMapLevels(a, 10, 40, 2, 4)
        A_Admin.SetMapLevels(b, 20, 60, 5, 8)
        local lo, hi, plo, phi = C_Map.GetMapLevels(a)
        assert(lo == 10 and hi == 40 and plo == 2 and phi == 4)
        lo, hi, plo, phi = C_Map.GetMapLevels(b)
        assert(lo == 20 and hi == 60 and plo == 5 and phi == 8)
        A_Admin.SetMapFlags(a, 1048576)
        A_Admin.SetMapFlags(b, 2)
        if C_Map.IsCityMap then
            assert(C_Map.IsCityMap(a) and not C_Map.IsCityMap(b))
        end
        assert(C_Map.GetMapLevels(99999999) == nil)
        assert(C_Map.MapHasArt(947) and not C_Map.MapHasArt(99999999))
    "#,
        )
        .unwrap();
}

//! Supplied battlefield map observations; no native vehicle catalog is seeded.

use crate::c_api::helpers::set_table_array;
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set_static};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::{LuaResult, Val, vm::gc::arena::GcRef, vm::state::LuaState, vm::table::Table};

pub use crate::lua_api::state_types::data::pvp_fields::BattlefieldVehicle;

pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetBattlefieldVehicles", query_vehicles)?;
    table_set_rust_fn_static(state, namespace, "GetBattlefieldVehicleInfo", query_vehicle)?;
    #[cfg(modern_retail_api)]
    {
        let globals = state.global;
        table_set_rust_fn_static(state, globals, "GetNumBattlefieldVehicles", count_vehicles)?;
        table_set_rust_fn_static(state, globals, "GetBattlefieldMapIconScale", map_icon_scale)?;
    }
    Ok(())
}

/// `GetNumBattlefieldVehicles()`. INFERRED: the vehicles on the map of the player.
#[cfg(modern_retail_api)]
fn count_vehicles(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = crate::c_api::c_map::best_map_for_player(state)? as i32;
    let count = read_map_vehicles(state, map_id)?.map_or(0, |vehicles| vehicles.len());
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// The size factor of the landmarks on the battlefield minimap. INFERRED: 1, so a landmark has the
/// stock size; the factor of each battlefield map is UNKNOWN.
#[cfg(any(modern_retail_api, feature = "client-wrath"))]
pub(crate) fn map_icon_scale(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(1.0));
    Ok(1)
}

fn read_map_vehicles(state: &LuaState, map_id: i32) -> LuaResult<Option<Vec<BattlefieldVehicle>>> {
    let sim = borrow_state(state)?;
    Ok(if sim.is_active_battlefield {
        sim.battlefield_vehicles.get(&map_id).cloned()
    } else {
        None
    })
}

fn query_vehicles(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = i32::from_stack(state, 1)?;
    let Some(vehicles) = read_map_vehicles(state, map_id)? else {
        return Ok(0);
    };
    let array = create_table(state);
    for (index, vehicle) in vehicles.iter().enumerate() {
        let record = create_vehicle_table(state, vehicle);
        set_table_array(state, array, (index + 1) as i64, record);
    }
    state.push(array);
    Ok(1)
}

fn query_vehicle(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let map_id = i32::from_stack(state, 2)?;
    let Some(vehicles) = read_map_vehicles(state, map_id)? else {
        return Ok(0);
    };
    let Some(vehicle) = index
        .checked_sub(1)
        .and_then(|index| vehicles.get(index as usize))
    else {
        return Ok(0);
    };
    let record = create_vehicle_table(state, vehicle);
    state.push(record);
    Ok(1)
}

fn create_vehicle_table(state: &mut LuaState, vehicle: &BattlefieldVehicle) -> Val {
    let table = create_table(state);
    let name = create_string(state, &vehicle.name);
    let atlas = create_string(state, &vehicle.atlas);
    for (key, value) in [
        ("x", Val::Num(vehicle.x)),
        ("y", Val::Num(vehicle.y)),
        ("name", name),
        ("isOccupied", Val::Bool(vehicle.is_occupied)),
        ("atlas", atlas),
        ("textureWidth", Val::Num(vehicle.texture_width)),
        ("textureHeight", Val::Num(vehicle.texture_height)),
        ("facing", Val::Num(vehicle.facing)),
        ("isPlayer", Val::Bool(vehicle.is_player)),
        ("isAlive", Val::Bool(vehicle.is_alive)),
        (
            "shouldDrawBelowPlayerBlips",
            Val::Bool(vehicle.should_draw_below_player_blips),
        ),
    ] {
        table_set_static(state, table, key, value);
    }
    table
}

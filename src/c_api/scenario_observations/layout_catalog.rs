//! Room template properties and occupancy of the existing housing layout.
use super::{borrow_state, borrow_state_mut, project, read_input, register_methods};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct LayoutCatalog {
    room_records_with_stairs: BTreeSet<u32>,
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct LayoutInput {
    room_records_with_stairs: BTreeSet<u32>,
    room_floors: HashMap<i32, i32>,
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let input: LayoutInput = read_input(state)?;
    let mut sim = borrow_state_mut(state)?;
    sim.housing.base_room_floors = input.room_floors;
    sim.scenario_observations.layout_catalog = LayoutCatalog {
        room_records_with_stairs: input.room_records_with_stairs,
    };
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_HousingLayout",
        &[
            // Retail and Forever HousingLayoutUIDocumentation.lua:11,249.
            ("AnyRoomsOnFloor", any_rooms_on_floor),
            ("HasStairs", has_stairs),
        ],
    )
}

fn any_rooms_on_floor(state: &mut LuaState) -> LuaResult<u32> {
    let floor = i32::from_stack(state, 1)?;
    let occupied = borrow_state(state)?
        .housing
        .base_room_floors
        .values()
        .any(|value| *value == floor);
    state.push(Val::Bool(occupied));
    Ok(1)
}

fn has_stairs(state: &mut LuaState) -> LuaResult<u32> {
    let record = u32::from_stack(state, 1)?;
    project(state, |o| {
        Val::Bool(o.layout_catalog.room_records_with_stairs.contains(&record))
    })
}

#[cfg(test)]
#[test]
fn room_catalog_preserves_records_and_floor_occupancy() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetHousingLayoutCatalog('{"roomFloors":{"111":2,"112":4},"roomRecordsWithStairs":[81]}')
        assert(C_HousingLayout.AnyRoomsOnFloor(2) and C_HousingLayout.AnyRoomsOnFloor(4))
        assert(not C_HousingLayout.AnyRoomsOnFloor(3))
        assert(C_HousingLayout.HasStairs(81) and not C_HousingLayout.HasStairs(91))
        A_Admin.SetHousingLayoutCatalog('{"roomFloors":{"113":3},"roomRecordsWithStairs":[91]}')
        assert(C_HousingLayout.AnyRoomsOnFloor(3) and not C_HousingLayout.AnyRoomsOnFloor(2))
        assert(not C_HousingLayout.AnyRoomsOnFloor(4))
        assert(not C_HousingLayout.HasStairs(81) and C_HousingLayout.HasStairs(91))
        A_Admin.SetHousingLayoutCatalog('{}')
        assert(not C_HousingLayout.AnyRoomsOnFloor(3) and not C_HousingLayout.HasStairs(91))
    "#).unwrap();
}

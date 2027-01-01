//! Point icons of the active scenario on the World Map (`ScenarioDataProvider.lua:23`).
use crate::c_api::{ensure_namespace, helpers::set_table_array};
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set_static};
use crate::lua_api::state::ScenarioMapIcon;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_ScenarioInfo")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetScenarioIconInfo",
        get_scenario_icon_info,
    )
}

// Retail, Forever and Mists ScenarioInfoDocumentation.lua (R88h195).
fn get_scenario_icon_info(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = i32::from_stack(state, 1)?;
    let icons = {
        let sim = borrow_state(state)?;
        let pois = sim.scenario_presentation.map_pois.get(&map_id);
        if pois.is_none() && !crate::c_api::c_map::has_known_map(&sim.maps, map_id) {
            return Ok(0);
        }
        pois.filter(|_| sim.scenario.in_scenario)
            .map(|row| row.icons.clone())
            .unwrap_or_default()
    };
    let result = create_table(state);
    for (index, icon) in icons.into_iter().enumerate() {
        let row = create_scenario_icon_row(state, icon);
        set_table_array(state, result, index as i64 + 1, row);
    }
    state.push(result);
    Ok(1)
}

fn create_scenario_icon_row(state: &mut LuaState, icon: ScenarioMapIcon) -> Val {
    let row = create_table(state);
    let atlas = create_string(state, &icon.atlas);
    let description = create_string(state, &icon.description);
    table_set_static(state, row, "x", Val::Num(icon.x));
    table_set_static(state, row, "y", Val::Num(icon.y));
    table_set_static(state, row, "atlas", atlas);
    table_set_static(state, row, "description", description);
    row
}

use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::frame_id_from_stack;
use rilua::vm::closure::RustFn;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) const SCENARIO_POI_METHODS: &[(&str, RustFn)] = &[
    ("DrawAll", draw_all_scenario_blobs),
    // No scenario area has a text of its own here; the stock provider shows the scenario step.
    ("GetScenarioTooltipText", |state| {
        state.push(Val::Nil);
        Ok(1)
    }),
];

// R88h195: DrawAll projects areas, not point icons. The host supplies vertices
// already projected into each compatible map's top-left normalized space.
fn draw_all_scenario_blobs(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let Some(blob) = sim.quest_blobs.get(&id) else {
        return Ok(0);
    };
    let map = i32::try_from(blob.map_id).ok();
    let polygons = map
        .and_then(|map| sim.scenario_presentation.map_pois.get(&map))
        .filter(|_| sim.scenario.in_scenario)
        .map(|row| {
            row.polygons
                .iter()
                .filter(|points| points.len() >= 3)
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    sim.quest_blobs.entry(id).or_default().scenario_polygons = polygons;
    sim.widgets.mark_visual_dirty(id);
    Ok(0)
}

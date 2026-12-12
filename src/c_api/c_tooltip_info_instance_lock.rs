//! R88h303: the indexed lockout feeds the builder. Presentation is inferred
//! from the separate InstanceLock_OnEnter dialog in GameDialogDefs.lua.
use crate::lua_api::globals::missing_surface::tooltip_info::{
    append_double_line, append_line, compose_tooltip, global_text, named_color,
};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SavedInstanceEncounter;
use rilua::{LuaResult, Val, runtime_error, vm::state::LuaState};

const USAGE: &str = "Usage: local data = C_TooltipInfo.GetInstanceLockEncountersComplete(index)";
const INSTANCE_LOCK: f64 = 15.0;

pub(crate) fn get_encounters(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = super::tooltip_getter_args::one_based_index(state, 1, USAGE)? else {
        return super::tooltip_data::unknown_getter_failure();
    };
    let encounters = {
        let sim = borrow_state(state)?;
        let Some(row) = sim.world.saved_instances.get(index) else {
            return super::tooltip_data::unknown_getter_failure();
        };
        row.encounters.clone()
    };
    if encounters.is_empty() {
        return super::tooltip_data::unknown_getter_failure();
    }
    let tooltip = compose_tooltip(state, INSTANCE_LOCK, None);
    state.push(tooltip);
    let mixed = encounters.iter().any(|boss| boss.defeated);
    let heading = label(state, if mixed { "BOSSES" } else { "ALL_BOSSES_ALIVE" })?;
    append_line(state, tooltip, 0.0, &heading, None);
    if mixed {
        for boss in encounters {
            append_boss(state, tooltip, boss)?;
        }
    }
    Ok(1)
}

fn label(state: &mut LuaState, key: &str) -> LuaResult<String> {
    global_text(state, key).ok_or_else(|| runtime_error(format!("missing global string {key}")))
}

fn append_boss(state: &mut LuaState, tooltip: Val, boss: SavedInstanceEncounter) -> LuaResult<()> {
    let (status, color) = if boss.defeated {
        ("BOSS_DEAD", "RED_FONT_COLOR")
    } else {
        ("BOSS_ALIVE", "GREEN_FONT_COLOR")
    };
    let text = label(state, status)?;
    let rgb = named_color(state, color)
        .ok_or_else(|| runtime_error(format!("missing named color {color}")))?;
    append_double_line(
        state,
        tooltip,
        0.0,
        &boss.boss_name,
        Some(rgb),
        &text,
        Some(rgb),
    );
    Ok(())
}

//! Duration snapshots from the modeled player cast/channel timeline.
use crate::lua_api::globals::lua_duration_object::{
    hide_duration_timing, push_timed_duration_object,
};
use crate::lua_api::methods::{borrow_state, table_set_num};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

#[derive(Clone, Copy)]
enum DurationKind {
    Cast,
    Channel,
    Empower { include_hold: bool },
}

pub(super) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "UnitCastingDuration", casting)?;
    LuaApiMut::register_function(lua, "UnitChannelDuration", channel)?;
    LuaApiMut::register_function(lua, "UnitEmpoweredChannelDuration", empowered)?;
    LuaApiMut::register_function(lua, "UnitEmpoweredStageDurations", stage_durations)?;
    LuaApiMut::register_function(lua, "UnitEmpoweredStagePercentages", stage_percentages)
}

/// `SecretReturns` in the documentation, unlike the channel functions.
fn casting(state: &mut LuaState) -> LuaResult<u32> {
    let count = push_duration(state, DurationKind::Cast)?;
    if count == 1 && !rilua::table_security::can_access_secrets(state) {
        hide_duration_timing(state)?;
    }
    Ok(count)
}

fn channel(state: &mut LuaState) -> LuaResult<u32> {
    push_duration(state, DurationKind::Channel)
}

fn empowered(state: &mut LuaState) -> LuaResult<u32> {
    let include_hold = Option::<bool>::from_stack(state, 2)?.unwrap_or(true);
    push_duration(state, DurationKind::Empower { include_hold })
}

fn stage_percentages(state: &mut LuaState) -> LuaResult<u32> {
    let include_hold = Option::<bool>::from_stack(state, 2)?.unwrap_or(true);
    if String::from_stack(state, 1)? != "player" {
        return Ok(0);
    }
    let timing = borrow_state(state)?
        .channeling
        .as_ref()
        .and_then(|cast| cast.empower.clone());
    let Some(timing) = timing else {
        return Ok(0);
    };
    let mut sections = timing.stage_durations;
    if include_hold {
        sections.push(timing.hold_at_max);
    }
    // Input validation requires positive stages and nonnegative hold time.
    let total: f64 = sections.iter().sum();
    let percentages = state.gc.alloc_table(rilua::vm::table::Table::new());
    for (index, seconds) in sections.into_iter().enumerate() {
        table_set_num(
            state,
            percentages,
            (index + 1) as f64,
            Val::Num(seconds / total),
        );
    }
    state.push(Val::Table(percentages));
    Ok(1)
}

fn stage_durations(state: &mut LuaState) -> LuaResult<u32> {
    let unit = rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, 1))?;
    if !matches!(unit, Val::Str(_)) {
        return Err(rilua::runtime_error(
            "UnitEmpoweredStageDurations requires a unit token",
        ));
    }
    if crate::lua_api::methods::val_to_string(state, unit).as_deref() != Some("player") {
        return Ok(0);
    }
    let timing = borrow_state(state)?
        .channeling
        .as_ref()
        .and_then(|cast| cast.empower.clone().map(|timing| (cast.start_time, timing)));
    let Some((start, timing)) = timing else {
        return Ok(0);
    };
    let mut sections = timing.stage_durations;
    sections.push(timing.hold_at_max);
    push_stage_durations(state, start, sections)
}

fn push_stage_durations(
    state: &mut LuaState,
    mut start: f64,
    sections: Vec<f64>,
) -> LuaResult<u32> {
    let durations = state.gc.alloc_table(rilua::vm::table::Table::new());
    state.push(Val::Table(durations));
    for (index, seconds) in sections.into_iter().enumerate() {
        // INFERRED: each object's clock starts at its stage boundary.
        push_timed_duration_object(state, start, seconds)?;
        let duration = state.stack_get(state.top - 1);
        table_set_num(state, durations, (index + 1) as f64, duration);
        state.pop();
        start += seconds;
    }
    Ok(1)
}

fn push_duration(state: &mut LuaState, kind: DurationKind) -> LuaResult<u32> {
    if String::from_stack(state, 1)? != "player" {
        return Ok(0);
    }
    let timing = {
        let sim = borrow_state(state)?;
        let cast = match kind {
            DurationKind::Cast => sim.casting.as_ref(),
            DurationKind::Channel => sim.channeling.as_ref(),
            DurationKind::Empower { .. } => sim.channeling.as_ref().filter(|c| c.empower.is_some()),
        };
        cast.map(|cast| {
            let seconds = match kind {
                DurationKind::Empower { include_hold: true } => {
                    cast.duration + cast.empower.as_ref().unwrap().hold_at_max
                }
                _ => cast.duration,
            };
            (cast.start_time, seconds)
        })
    };
    let Some((start, seconds)) = timing else {
        return Ok(0);
    };
    push_timed_duration_object(state, start, seconds)
}

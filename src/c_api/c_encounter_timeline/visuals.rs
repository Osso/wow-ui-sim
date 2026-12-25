//! Default event colors and icon slots; no secret-aspect enforcement.
use super::read_id;
use crate::lua_api::global_colors::client_color_rgba;
use crate::lua_api::methods::{borrow_state, call_function_state};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

/// `Enum.EncounterTimelineViewType.Bars`.
const BARS_VIEW: u8 = 2;

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetEventColor", color)?;
    table_set_rust_fn_static(state, namespace, "SetEventIconTextures", icons)
}

/// The color without an override. Script and Edit Mode events have no encounter
/// event record, so no `SetEventColor` override applies to them.
fn color(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_id(state)?;
    check_override_trigger(state)?;
    let Some(name) = default_color_name(state, id)? else {
        return Ok(0);
    };
    // UNKNOWN: Forever has no GlobalColor row for these names; white is simulator policy.
    let (r, g, b, a) = client_color_rgba(state, name).unwrap_or((1.0, 1.0, 1.0, 1.0));
    let function = crate::c_api::global_val(state, "CreateColor");
    let value = call_function_state(state, function, &[r, g, b, a].map(Val::Num))?;
    state.push(value);
    Ok(1)
}

fn check_override_trigger(state: &LuaState) -> LuaResult<()> {
    match stack_val(state, 2) {
        Val::Nil => Ok(()),
        Val::Num(value) if [0.0, 1.0, 2.0].contains(&value) => Ok(()),
        _ => Err(runtime_error("unknown encounter color trigger")),
    }
}

/// INFERRED: the timeline setting that picks the color (clean-room 264) is the
/// view type. `None` for an unknown event.
fn default_color_name(state: &LuaState, id: u32) -> LuaResult<Option<&'static str>> {
    let sim = borrow_state(state)?;
    let timeline = &sim.encounter_timeline;
    let name = if timeline.view == BARS_VIEW {
        "ENCOUNTER_TIMELINE_TIMER_COLOR"
    } else {
        "ENCOUNTER_TIMELINE_SPELL_NAME_COLOR"
    };
    Ok(timeline.events.contains_key(&id).then_some(name))
}

fn call_method(state: &mut LuaState, object: Val, method: &str, argument: Val) -> LuaResult<()> {
    let key = state.gc.intern_string(method.as_bytes());
    let function = state.gettable(object, Val::Str(key))?;
    call_function_state(state, function, &[object, argument])?;
    Ok(())
}

fn mask(state: &LuaState) -> LuaResult<u32> {
    match stack_val(state, 2) {
        Val::Num(value) if (0.0..=f64::from(u32::MAX)).contains(&value) && value.fract() == 0.0 => {
            Ok(value as u32)
        }
        _ => Err(runtime_error("icon mask must be a nonnegative integer")),
    }
}

fn icons(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_id(state)?;
    let selected = mask(state)?;
    let table = stack_val(state, 3);
    let Val::Table(reference) = table else {
        return Err(runtime_error("icon textures must be an array"));
    };
    let info = borrow_state(state)?
        .encounter_timeline
        .events
        .get(&id)
        .map(|event| event.info.clone());
    let Some(info) = info else { return Ok(0) };
    let bits: Vec<_> = (0..10)
        .map(|shift| 1u32 << shift)
        .filter(|bit| info.icons & selected & bit != 0)
        .collect();
    let count = state
        .gc
        .tables
        .get(reference)
        .map_or(0, |table| table.len(&state.gc.string_arena));
    for index in 1..=count {
        let texture = state.gettable(table, Val::Num(index as f64))?;
        assign_icon(state, texture, bits.get(index - 1).copied(), info.icon)?;
    }
    Ok(0)
}

fn assign_icon(state: &mut LuaState, texture: Val, bit: Option<u32>, icon: u32) -> LuaResult<()> {
    let atlas = match bit {
        Some(128) => Some("roleicon-tiny-tank"),
        Some(256) => Some("roleicon-tiny-healer"),
        Some(512) => Some("roleicon-tiny-dps"),
        _ => None,
    };
    if let Some(atlas) = atlas {
        let value = state.gc.intern_string(atlas.as_bytes());
        call_method(state, texture, "SetAtlas", Val::Str(value))?;
    } else {
        let value = bit.map_or(Val::Nil, |_| Val::Num(f64::from(icon)));
        call_method(state, texture, "SetTexture", value)?;
    }
    call_method(
        state,
        texture,
        "SetAlpha",
        Val::Num(if bit.is_some() { 1.0 } else { 0.0 }),
    )
}

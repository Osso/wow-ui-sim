//! Color and sound overrides of supplied encounter records, stored per trigger.
use super::ensure_namespace;
use crate::c_api::{c_encounter_events, helpers::global_val};
use crate::lua_api::methods::{
    call_function_state, create_table, registry_table_or_create, table_get, table_set,
    val_to_string,
};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

const STATE_REGISTRY_KEY: &str = "__wow_C_EncounterEvents_state";
const COLORS_KEY: &str = "colors";
const SOUNDS_KEY: &str = "sounds";
const NEXT_HANDLE_KEY: &str = "nextSoundHandle";
/// `Enum.EncounterEventColorTrigger.TimelineEventHighlight`.
const LAST_COLOR_TRIGGER: i32 = 2;
const GET_COLOR_USAGE: &str =
    "local color = C_EncounterEvents.GetEventColor(encounterEventID, trigger)";
const SET_COLOR_USAGE: &str =
    "C_EncounterEvents.SetEventColor(encounterEventID, trigger [, color])";
/// `Enum.EncounterEventColorTrigger.TimelineEvent`, for the 12.0.7 timeline query.
#[cfg(any(feature = "retail-12-0-7", feature = "retail-12-1-0"))]
const TIMELINE_EVENT_TRIGGER: i32 = 1;

pub(super) fn register_encounter_events_surface(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_EncounterEvents")?;
    register_encounter_timeline_surface(state)?;
    ensure_encounter_events_state(state);
    table_set_rust_fn_static(state, ns, "GetEventColor", get_event_color)?;
    c_encounter_events::register(state)?;
    table_set_rust_fn_static(state, ns, "GetEventSound", get_event_sound)?;
    table_set_rust_fn_static(state, ns, "PlayEventSound", play_event_sound)?;
    table_set_rust_fn_static(state, ns, "SetEventColor", set_event_color)?;
    table_set_rust_fn_static(state, ns, "SetEventSound", set_event_sound)?;
    Ok(())
}

#[cfg(any(feature = "retail-12-0-7", feature = "retail-12-1-0"))]
fn register_encounter_timeline_surface(state: &mut LuaState) -> LuaResult<()> {
    if cfg!(feature = "retail-12-1-0") {
        // The modeled PTR namespace owns its ColorMixin return contract.
        return Ok(());
    }
    let timeline = ensure_namespace(state, "C_EncounterTimeline")?;
    table_set_rust_fn_static(state, timeline, "GetEventColor", get_timeline_event_color)
}

#[cfg(not(any(feature = "retail-12-0-7", feature = "retail-12-1-0")))]
fn register_encounter_timeline_surface(_state: &mut LuaState) -> LuaResult<()> {
    Ok(())
}

#[cfg(any(feature = "retail-12-0-7", feature = "retail-12-1-0"))]
fn get_timeline_event_color(state: &mut LuaState) -> LuaResult<u32> {
    let color = parse_event_id(stack_val(state, 1), state)
        .and_then(|event_id| copy_event_color(state, event_id, TIMELINE_EVENT_TRIGGER));
    push_timeline_color_components(state, color);
    Ok(4)
}

#[cfg(any(feature = "retail-12-0-7", feature = "retail-12-1-0"))]
fn push_timeline_color_components(state: &mut LuaState, color: Option<Val>) {
    let color = color.unwrap_or(Val::Nil);
    for key in ["r", "g", "b", "a"] {
        let component = color_component(state, color, key);
        state.push(component);
    }
}

#[cfg(any(feature = "retail-12-0-7", feature = "retail-12-1-0"))]
fn color_component(state: &mut LuaState, color: Val, key: &str) -> Val {
    match table_get(state, color, key) {
        Val::Num(value) => Val::Num(value),
        _ => Val::Num(1.0),
    }
}

/// The `(encounterEventID, trigger)` arguments that the color and sound calls share.
fn event_trigger_args(state: &mut LuaState) -> Option<(u32, i32)> {
    let event_id = parse_event_id(stack_val(state, 1), state)?;
    let trigger = parse_trigger(stack_val(state, 2), state)?;
    Some((event_id, trigger))
}

/// The trigger of a color call. Native raises for a missing, non-numeric or
/// undeclared one.
fn color_trigger(state: &mut LuaState, usage: &str) -> LuaResult<i32> {
    parse_trigger(stack_val(state, 2), state)
        .filter(|trigger| *trigger <= LAST_COLOR_TRIGGER)
        .ok_or_else(|| runtime_error(format!("Usage: {usage}")))
}

/// One value: the override, or nil for an unset slot or an unknown event.
fn get_event_color(state: &mut LuaState) -> LuaResult<u32> {
    let trigger = color_trigger(state, GET_COLOR_USAGE)?;
    let color = match parse_event_id(stack_val(state, 1), state) {
        Some(event_id) => trigger_value(state, COLORS_KEY, event_id, trigger),
        None => Val::Nil,
    };
    let color = match color {
        Val::Nil => Val::Nil,
        color => create_color_mixin(state, color)?,
    };
    state.push(color);
    Ok(1)
}

fn set_event_color(state: &mut LuaState) -> LuaResult<u32> {
    let trigger = color_trigger(state, SET_COLOR_USAGE)?;
    let color = match stack_val(state, 3) {
        value @ Val::Table(_) => copy_color_table(state, value),
        Val::Nil => Val::Nil,
        _ => return Err(runtime_error(format!("Usage: {SET_COLOR_USAGE}"))),
    };
    let Some(event_id) = parse_event_id(stack_val(state, 1), state) else {
        return Ok(0);
    };
    if c_encounter_events::contains(state, event_id)? {
        set_trigger_value(state, COLORS_KEY, event_id, trigger, color);
    }
    Ok(0)
}

/// The documented `colorRGBA` return with `ColorMixin`: a new object for each read.
fn create_color_mixin(state: &mut LuaState, color: Val) -> LuaResult<Val> {
    let components = ["r", "g", "b", "a"].map(|key| table_get(state, color, key));
    let factory = global_val(state, "CreateColor");
    call_function_state(state, factory, &components)
}

fn set_event_color(state: &mut LuaState) -> LuaResult<u32> {
    let Some((event_id, trigger)) = event_trigger_args(state) else {
        return Ok(0);
    };
    if !c_encounter_events::contains(state, event_id)? {
        return Ok(0);
    }

    let color = match stack_val(state, 3) {
        value @ Val::Table(_) => copy_color_table(state, value),
        _ => Val::Nil,
    };
    set_trigger_value(state, COLORS_KEY, event_id, trigger, color);
    Ok(0)
}

fn get_event_sound(state: &mut LuaState) -> LuaResult<u32> {
    let Some((event_id, trigger)) = event_trigger_args(state) else {
        return Ok(0);
    };
    match copy_event_sound(state, event_id, trigger) {
        Some(sound) => {
            state.push(sound);
            Ok(1)
        }
        None => Ok(0),
    }
}

fn set_event_sound(state: &mut LuaState) -> LuaResult<u32> {
    let Some((event_id, trigger)) = event_trigger_args(state) else {
        return Ok(0);
    };
    if !c_encounter_events::contains(state, event_id)? {
        return Ok(0);
    }

    let sound = match stack_val(state, 3) {
        value @ Val::Table(_) => copy_sound_table(state, value),
        _ => Val::Nil,
    };
    set_trigger_value(state, SOUNDS_KEY, event_id, trigger, sound);
    Ok(0)
}

/// The `[event][trigger]` entry of the color or sound store.
fn trigger_value(state: &mut LuaState, store: &str, event_id: u32, trigger: i32) -> Val {
    let event_state = ensure_encounter_events_state(state);
    let values = table_get(state, event_state, store);
    let triggers = get_num_key(state, values, event_id as f64);
    get_num_key(state, triggers, trigger as f64)
}

fn set_trigger_value(state: &mut LuaState, store: &str, event_id: u32, trigger: i32, value: Val) {
    let event_state = ensure_encounter_events_state(state);
    let values = table_get(state, event_state, store);
    let triggers = ensure_trigger_table(state, values, event_id);
    set_num_key(state, triggers, trigger as f64, value);
}

fn ensure_trigger_table(state: &mut LuaState, values: Val, event_id: u32) -> Val {
    match get_num_key(state, values, event_id as f64) {
        table @ Val::Table(_) => table,
        _ => {
            let trigger_table = create_table(state);
            set_num_key(state, values, event_id as f64, trigger_table);
            trigger_table
        }
    }
}

fn play_event_sound(state: &mut LuaState) -> LuaResult<u32> {
    let Some((event_id, trigger)) = event_trigger_args(state) else {
        return Ok(0);
    };
    if copy_event_sound(state, event_id, trigger).is_none() {
        return Ok(0);
    }

    let event_state = ensure_encounter_events_state(state);
    let next_handle = match table_get(state, event_state, NEXT_HANDLE_KEY) {
        Val::Num(number) if number >= 1.0 => number as i32,
        _ => 1,
    };
    table_set(
        state,
        event_state,
        NEXT_HANDLE_KEY,
        Val::Num((next_handle + 1) as f64),
    );
    state.push(Val::Num(next_handle as f64));
    Ok(1)
}

fn ensure_encounter_events_state(state: &mut LuaState) -> Val {
    let event_state = registry_table_or_create(state, STATE_REGISTRY_KEY);
    if !matches!(table_get(state, event_state, COLORS_KEY), Val::Table(_)) {
        let colors = create_table(state);
        table_set(state, event_state, COLORS_KEY, colors);
    }
    if !matches!(table_get(state, event_state, SOUNDS_KEY), Val::Table(_)) {
        let sounds = create_table(state);
        table_set(state, event_state, SOUNDS_KEY, sounds);
    }
    if matches!(table_get(state, event_state, NEXT_HANDLE_KEY), Val::Nil) {
        table_set(state, event_state, NEXT_HANDLE_KEY, Val::Num(1.0));
    }
    event_state
}

fn copy_event_color(state: &mut LuaState, event_id: u32, trigger: i32) -> Option<Val> {
    match trigger_value(state, COLORS_KEY, event_id, trigger) {
        Val::Nil => None,
        color => Some(copy_color_table(state, color)),
    }
}

fn copy_event_sound(state: &mut LuaState, event_id: u32, trigger: i32) -> Option<Val> {
    match trigger_value(state, SOUNDS_KEY, event_id, trigger) {
        Val::Nil => None,
        sound => Some(copy_sound_table(state, sound)),
    }
}

fn get_num_key(state: &LuaState, table: Val, key: f64) -> Val {
    let Val::Table(table_ref) = table else {
        return Val::Nil;
    };
    state
        .gc
        .tables
        .get(table_ref)
        .map(|table| table.get(Val::Num(key), &state.gc.string_arena))
        .unwrap_or(Val::Nil)
}

fn set_num_key(state: &mut LuaState, table: Val, key: f64, value: Val) {
    let Val::Table(table_ref) = table else {
        return;
    };
    if let Some(table) = state.gc.tables.get_mut(table_ref) {
        let _ = table.raw_set(Val::Num(key), value, &state.gc.string_arena);
    }
    state.gc.barrier_back(table_ref);
}

fn copy_color_table(state: &mut LuaState, color: Val) -> Val {
    let copy = create_table(state);
    for key in ["r", "g", "b", "a"] {
        let value = table_get(state, color, key);
        if !matches!(value, Val::Nil) {
            table_set(state, copy, key, value);
        }
    }
    copy
}

fn copy_sound_table(state: &mut LuaState, sound: Val) -> Val {
    let copy = create_table(state);
    for key in ["file", "channel", "volume"] {
        let value = table_get(state, sound, key);
        if !matches!(value, Val::Nil) {
            table_set(state, copy, key, value);
        }
    }
    copy
}

fn parse_event_id(value: Val, state: &mut LuaState) -> Option<u32> {
    parse_positive_u32(value, state)
}

fn parse_trigger(value: Val, state: &mut LuaState) -> Option<i32> {
    parse_nonnegative_i32(value, state)
}

fn parse_positive_u32(value: Val, state: &mut LuaState) -> Option<u32> {
    match value {
        Val::Num(number) if number > 0.0 => Some(number as u32),
        Val::Str(_) => val_to_string(state, value)
            .and_then(|text| text.parse::<u32>().ok())
            .filter(|number| *number > 0),
        _ => None,
    }
}

fn parse_nonnegative_i32(value: Val, state: &mut LuaState) -> Option<i32> {
    match value {
        Val::Num(number) if number >= 0.0 => Some(number as i32),
        Val::Str(_) => val_to_string(state, value)
            .and_then(|text| text.parse::<i32>().ok())
            .filter(|number| *number >= 0),
        _ => None,
    }
}

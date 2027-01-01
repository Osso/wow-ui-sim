//! `C_PingSecure` callback slots, radial-frame creation, error display and sends.
//!
//! Retail 12.1.5 (WM38, WM38F, WM47, WM51) refuses tainted callers of every
//! member before reading arguments, creates the radial frame once, dispatches
//! `PING_SYSTEM_ERROR`, selects UI receivers and sends pings. Earlier epochs
//! keep callback storage and a no-op `CreateFrame`. Forever models selected
//! members on the secure namespace, following its pinned declaration; the
//! runtime semantics of those members are inferred from Retail and its consumers.

use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::globals::real::protected_globals::{
    protected_call_refused, refuse_tainted_caller,
};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::call_function_state;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::frame_ref;
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::table_set;
use crate::lua_api::methods::val_to_string;
use crate::lua_api::script_helpers::call_error_handler_state;
use crate::lua_api::taint::keep_frame_taint;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use crate::widget::AnchorPoint;
use rilua::table_security::unwrap_secret;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

mod burst;
pub mod eligibility;
#[cfg(feature = "client-wowforever")]
pub mod forever_world;
pub mod sends;
pub mod targeting;

const CALLBACK_TABLE_KEY: &str = "__wow_ping_secure_callbacks";
const RADIAL_FRAME_SIDE: f32 = 10.0;

/// WM38 and PingManagerSecureDocumentation.lua describe the Retail 12.1.5 surface.
pub fn is_retail_12_1_5() -> bool {
    crate::client_profile::ACTIVE.uses_retail_model() && cfg!(feature = "retail-12-1-5")
}

#[cfg(modern_retail_api)]
pub fn register_ping_target_options(state: &mut LuaState) -> LuaResult<()> {
    // Retail, PTR and Forever PingConstantsDocumentation.lua:70–79.
    let enums = super::ensure_enum_table(state);
    for (name, fields) in [
        (
            "PingTargetOption",
            [("All", 0), ("Environment", 1), ("Units", 2)],
        ),
        (
            "PingTargetOptionMeta",
            [("MinValue", 0), ("MaxValue", 2), ("NumValues", 3)],
        ),
    ] {
        let group = super::ensure_paired_table_field(state, enums, name)?;
        for (field, value) in fields {
            super::set_namespace_member(state, group, field, Val::Num(f64::from(value)))?;
        }
    }
    Ok(())
}

pub fn register_callback_setters(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    for (name, function) in PING_SECURE_CALLBACK_SETTERS {
        table_set_rust_fn_static(state, table_ref, name, *function)?;
    }
    Ok(())
}

const PING_SECURE_CALLBACK_SETTERS: &[(&str, fn(&mut LuaState) -> LuaResult<u32>)] = &[
    (
        "SetPendingPingOffScreenCallback",
        set_pending_ping_off_screen_callback,
    ),
    (
        "SetPingCooldownStartedCallback",
        set_ping_cooldown_started_callback,
    ),
    (
        "SetPingPinFrameAddedCallback",
        set_ping_pin_frame_added_callback,
    ),
    (
        "SetPingPinFrameRemovedCallback",
        set_ping_pin_frame_removed_callback,
    ),
    (
        "SetPingPinFrameScreenClampStateUpdatedCallback",
        set_ping_pin_frame_screen_clamp_state_updated_callback,
    ),
    (
        "SetPingRadialWheelCreatedCallback",
        set_ping_radial_wheel_created_callback,
    ),
    ("SetSendMacroPingCallback", set_send_macro_ping_callback),
    (
        "SetTogglePingListenerCallback",
        set_toggle_ping_listener_callback,
    ),
];

/// WM47 Q10: the parentless frame's CENTER is anchored to WorldFrame's BOTTOMLEFT
/// at zero offsets; MEDIUM strata and level 0 are the frame defaults. WM51-F5/F6:
/// the native side (10/1024)/S x M is exactly 10 GetCursorPosition units, the
/// simulator's layout canvas (INFERRED), on every screen.
pub fn place_radial_frame(state: &LuaState, frame_id: u64) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let world_frame = sim
        .widgets
        .get_id_by_name("WorldFrame")
        .ok_or_else(|| runtime_error("C_PingSecure.CreateFrame requires WorldFrame"))?;
    if let Some(frame) = sim.widgets.get_mut_for_anchor_edit(frame_id) {
        frame.set_size(RADIAL_FRAME_SIDE, RADIAL_FRAME_SIDE);
        frame.set_point(
            AnchorPoint::Center,
            Some(world_frame as usize),
            AnchorPoint::BottomLeft,
            0.0,
            0.0,
        );
    }
    sim.widgets.add_anchor_dependent(world_frame, frame_id);
    sim.widgets.mark_anchor_rect_dirty(frame_id);
    Ok(())
}

pub fn notify_radial_wheel_created(state: &mut LuaState, frame_id: u64) -> LuaResult<()> {
    let callbacks = callback_table(state);
    let callback = table_get(state, callbacks, "pingRadialWheelCreated");
    if !matches!(callback, Val::Function(_)) {
        return Ok(());
    }
    let frame = frame_ref(state, frame_id)?;
    // WM38: callback wrappers isolate Lua errors from the native caller.
    if let Err(error) = keep_frame_taint(state, |state| {
        call_function_state(state, callback, &[frame])
    }) {
        call_error_handler_state(state, &error.to_string());
    }
    Ok(())
}

/// WM38: nonempty string-compatible text dispatches `PING_SYSTEM_ERROR`.
pub fn display_error(state: &mut LuaState) -> LuaResult<u32> {
    if refuse_tainted_caller(state)? {
        return Ok(0);
    }
    let text = read_error_text(state)?;
    if !text.is_empty() {
        let message = Val::Str(state.gc.intern_string(text.as_bytes()));
        dispatch_event_now(state, "PING_SYSTEM_ERROR", &[message])?;
    }
    Ok(0)
}

fn read_error_text(state: &LuaState) -> LuaResult<String> {
    let value = unwrap_secret(state, stack_val(state, 1))?;
    let text = match value {
        Val::Str(_) => val_to_string(state, value),
        Val::Num(_) => Some(value.to_string()),
        _ => None,
    };
    text.ok_or_else(|| runtime_error("Usage: C_PingSecure.DisplayError(error)"))
}

fn set_pending_ping_off_screen_callback(state: &mut LuaState) -> LuaResult<u32> {
    set_namespace_callback(state, "pendingPingOffScreen")
}

pub fn clear_pending_ping_off_screen_callback(state: &mut LuaState) -> LuaResult<u32> {
    clear_callback(state, "pendingPingOffScreen")
}

fn set_ping_cooldown_started_callback(state: &mut LuaState) -> LuaResult<u32> {
    set_namespace_callback(state, "pingCooldownStarted")
}

fn set_ping_pin_frame_added_callback(state: &mut LuaState) -> LuaResult<u32> {
    set_namespace_callback(state, "pingPinFrameAdded")
}

fn set_ping_pin_frame_removed_callback(state: &mut LuaState) -> LuaResult<u32> {
    set_namespace_callback(state, "pingPinFrameRemoved")
}

fn set_ping_pin_frame_screen_clamp_state_updated_callback(state: &mut LuaState) -> LuaResult<u32> {
    set_namespace_callback(state, "pingPinFrameScreenClampStateUpdated")
}

fn set_ping_radial_wheel_created_callback(state: &mut LuaState) -> LuaResult<u32> {
    set_namespace_callback(state, "pingRadialWheelCreated")
}

// Forever 70707 PingManagerDocumentation.lua:53–73.
pub fn register_forever_public_members(state: &mut LuaState) -> LuaResult<()> {
    register_macro_ping(state)?;
    let namespace = ensure_namespace(state, "C_Ping")?;
    table_set_rust_fn_static(state, namespace, "TogglePingListener", toggle_ping_listener)
}

pub fn toggle_ping_listener(state: &mut LuaState) -> LuaResult<u32> {
    if protected_call_refused(state, false)? {
        return Ok(0);
    }
    let down = unwrap_secret(state, stack_val(state, 1))?;
    if !matches!(down, Val::Bool(_)) {
        return Err(runtime_error(
            "C_Ping.TogglePingListener requires a Boolean",
        ));
    }
    dispatch_ping_callback(state, "togglePingListener", down);
    Ok(0)
}

pub fn register_macro_ping(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Ping")?;
    table_set_rust_fn_static(state, namespace, "SendMacroPing", send_macro_ping)
}

// INFERRED: the ordinary macro command submits its payload to the registered
// secure PingManager callback, which selects the target and sends the ping.
fn send_macro_ping(state: &mut LuaState) -> LuaResult<u32> {
    if protected_call_refused(state, false)? {
        return Ok(0);
    }
    let info = unwrap_secret(state, stack_val(state, 1))?;
    if !matches!(info, Val::Table(_)) {
        return Err(runtime_error("C_Ping.SendMacroPing requires PingMacroInfo"));
    }
    dispatch_ping_callback(state, "sendMacroPing", info);
    Ok(0)
}

fn dispatch_ping_callback(state: &mut LuaState, name: &str, input: Val) {
    let callbacks = callback_table(state);
    let callback = table_get(state, callbacks, name);
    if matches!(callback, Val::Function(_)) {
        if let Err(error) = keep_frame_taint(state, |state| {
            call_function_state(state, callback, &[input])
        }) {
            call_error_handler_state(state, &error.to_string());
        }
    }
}

fn set_send_macro_ping_callback(state: &mut LuaState) -> LuaResult<u32> {
    set_namespace_callback(state, "sendMacroPing")
}

fn set_toggle_ping_listener_callback(state: &mut LuaState) -> LuaResult<u32> {
    set_namespace_callback(state, "togglePingListener")
}

/// Retail 12.1.5 setters refuse tainted callers, then replace the slot with a
/// required callback; earlier epochs store the argument as given.
fn set_namespace_callback(state: &mut LuaState, key: &str) -> LuaResult<u32> {
    if !is_retail_12_1_5() {
        return store_stack_callback(state, key);
    }
    if refuse_tainted_caller(state)? {
        return Ok(0);
    }
    let callback = read_required_callback(state)?;
    let callbacks = callback_table(state);
    table_set(state, callbacks, key, callback);
    Ok(0)
}

/// WM38: a required callback read through the secret-aware converter.
/// INFERRED: only functions convert; missing, nil and other values are argument errors.
fn read_required_callback(state: &LuaState) -> LuaResult<Val> {
    let callback = unwrap_secret(state, stack_val(state, 1))?;
    match callback {
        Val::Function(_) => Ok(callback),
        _ => Err(runtime_error("ping callback must be a function")),
    }
}

fn store_stack_callback(state: &mut LuaState, key: &str) -> LuaResult<u32> {
    let callbacks = callback_table(state);
    table_set(state, callbacks, key, stack_val(state, 1));
    Ok(0)
}

fn clear_callback(state: &mut LuaState, key: &str) -> LuaResult<u32> {
    let callbacks = callback_table(state);
    table_set(state, callbacks, key, Val::Nil);
    Ok(0)
}

fn callback_table(state: &mut LuaState) -> Val {
    let key = state.gc.intern_string(CALLBACK_TABLE_KEY.as_bytes());
    let current = state
        .gc
        .tables
        .get(state.global)
        .map(|globals| globals.get_str(key, &state.gc.string_arena))
        .unwrap_or(Val::Nil);
    if matches!(current, Val::Table(_)) {
        return current;
    }

    let callbacks = create_table(state);
    if let Some(globals) = state.gc.tables.get_mut(state.global) {
        let _ = globals.raw_set(Val::Str(key), callbacks, &state.gc.string_arena);
    }
    state.gc.barrier_back(state.global);
    callbacks
}

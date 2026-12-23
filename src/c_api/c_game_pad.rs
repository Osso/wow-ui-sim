//! Bounded Forever gamepad capability, mapped sticks and free-look-hover policy.

#[cfg(ptr_forever_api)]
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::{borrow_state, create_table, table_set_static};
#[cfg(ptr_forever_api)]
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::stack_val;
#[cfg(ptr_forever_api)]
use crate::lua_bridge::table_set_rust_fn_static;
#[cfg(ptr_forever_api)]
use rilua::runtime_error;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Simulator input for one named stick. Coordinates are model inputs only;
/// publishing their Euclidean length is inferred policy, not native verification.
#[derive(Clone, Debug, PartialEq)]
pub struct MappedStick {
    pub config_name: String,
    pub x: f64,
    pub y: f64,
}

/// Ordered sticks for an explicitly configured environment-local snapshot.
/// This is deliberately not a physical device or the full native mapped state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MappedStickSnapshot {
    pub sticks: Vec<MappedStick>,
}

#[cfg(ptr_forever_api)]
pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_GamePad")?;
    if !crate::client_profile::ACTIVE.uses_retail_model() {
        table_set_rust_fn_static(
            state,
            namespace,
            "GetDeviceMappedState",
            get_device_mapped_state,
        )?;
    }
    table_set_rust_fn_static(
        state,
        namespace,
        "StickIndexToConfigName",
        stick_index_to_config_name,
    )?;
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        table_set_rust_fn_static(state, namespace, "IsEnabled", is_enabled)?;
    }
    table_set_rust_fn_static(
        state,
        namespace,
        "GetAllowHoverEventsWithFreeLook",
        get_allow_hover_events_with_free_look,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "SetAllowHoverEventsWithFreeLook",
        set_allow_hover_events_with_free_look,
    )?;
    super::gamepad_configuration::register(state)
}

#[cfg(ptr_forever_api)]
fn is_enabled(state: &mut LuaState) -> LuaResult<u32> {
    // Explicit supplied capability, independent of mapped sticks. Projecting the
    // existing GamePadEnable CVar is simulator policy, not native detection.
    let enabled = borrow_state(state)?.cvars.get_bool("GamePadEnable");
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(ptr_forever_api)]
fn get_allow_hover_events_with_free_look(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.gamepad_allow_hover_events_with_free_look;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(ptr_forever_api)]
fn set_allow_hover_events_with_free_look(state: &mut LuaState) -> LuaResult<u32> {
    // AllowedWhenUntainted: use VM access checks without clearing caller taint.
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let Val::Bool(enabled) = value else {
        return Err(runtime_error(
            "C_GamePad.SetAllowHoverEventsWithFreeLook requires a boolean",
        ));
    };
    {
        let mut sim = borrow_state_mut(state)?;
        if sim.gamepad_allow_hover_events_with_free_look == enabled {
            return Ok(0);
        }
        sim.gamepad_allow_hover_events_with_free_look = enabled;
    }
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::WowForever {
        return Ok(0);
    }
    // Change-only publication and state-before-callback are simulator guesses.
    fire_named_event_state(
        state,
        "GAME_PAD_ALLOW_HOVER_EVENTS_WITH_FREE_LOOK_CHANGED",
        &[Val::Bool(enabled)],
    );
    Ok(0)
}

/// Shared by Retail, PTR and Forever. Without a mapped identity and without a
/// configured stick snapshot there is no state.
pub(crate) fn get_device_mapped_state(state: &mut LuaState) -> LuaResult<u32> {
    let Ok(identity) = read_mapped_identity(state)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let snapshot = borrow_state(state)?.gamepad_mapped_sticks.clone();
    let snapshot = snapshot.or_else(|| identity.as_ref().map(|_| MappedStickSnapshot::default()));
    let Some(snapshot) = snapshot else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let mapped = encode_mapped_sticks(state, &snapshot);
    if let Some((name, label)) = identity {
        super::gamepad_runtime::encode_identity(state, mapped, &name, &label);
    }
    if crate::client_profile::ACTIVE.uses_retail_model() {
        encode_empty_buttons_and_axes(state, mapped);
    }
    Ok(1)
}

fn read_mapped_identity(state: &LuaState) -> LuaResult<Result<Option<(String, String)>, ()>> {
    let requested = stack_val(state, 1);
    let sim = borrow_state(state)?;
    let gamepad = &sim.gamepad_runtime;
    if !gamepad.request_matches(requested) {
        return Ok(Err(()));
    }
    Ok(Ok(gamepad.mapped_identity()))
}

fn encode_empty_buttons_and_axes(state: &mut LuaState, mapped: Val) {
    for (count, array) in [("buttonCount", "buttons"), ("axisCount", "axes")] {
        let samples = create_table(state);
        table_set_static(state, mapped, count, Val::Num(0.0));
        table_set_static(state, mapped, array, samples);
    }
}

fn encode_mapped_sticks(state: &mut LuaState, snapshot: &MappedStickSnapshot) -> Val {
    let mapped = create_table(state);
    state.push(mapped);
    table_set_static(
        state,
        mapped,
        "stickCount",
        Val::Num(snapshot.sticks.len() as f64),
    );
    let sticks = create_table(state);
    table_set_static(state, mapped, "sticks", sticks);
    for (index, stick) in snapshot.sticks.iter().enumerate() {
        let value = create_table(state);
        super::helpers::set_table_array(state, sticks, (index + 1) as i64, value);
        table_set_static(state, value, "len", Val::Num(stick.x.hypot(stick.y)));
    }
    mapped
}

#[cfg(ptr_forever_api)]
fn stick_index_to_config_name(state: &mut LuaState) -> LuaResult<u32> {
    // Only the ordinary numeric loop is source-observed. No coercion or
    // implicit secret unwrapping; rejection is explicit simulator policy.
    let Val::Num(index) = stack_val(state, 1) else {
        return Err(runtime_error(
            "C_GamePad.StickIndexToConfigName requires an ordinary numeric index",
        ));
    };
    let name = if index.is_finite() && index >= 0.0 && index.fract() == 0.0 {
        borrow_state(state)?
            .gamepad_mapped_sticks
            .as_ref()
            .and_then(|snapshot| snapshot.sticks.get(index as usize))
            .map(|stick| stick.config_name.clone())
    } else {
        None
    };
    let value = match name {
        Some(name) => Val::Str(state.gc.intern_string(name.as_bytes())),
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

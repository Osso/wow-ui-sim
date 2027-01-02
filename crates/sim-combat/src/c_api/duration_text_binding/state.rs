//! Scalar binding state and live duration sampling for the existing provider.
use crate::lua_api::globals::lua_duration_object::core::{Query, read_query_value};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::table_security::unwrap_secret;
use rilua::vm::{state::LuaState, value::Userdata};
use rilua::{LuaResult, Val, runtime_error};
#[cfg(feature = "forbidden-aspects")]
use sim_base::lua_api::globals::real::usage_errors::usage_error;

struct BindingSettings {
    enabled: bool,
    interval: f64,
    modifier: f64,
}

pub(super) fn create(state: &mut LuaState) -> LuaResult<u32> {
    let metatable = rilua::stdlib::new_metatable(state, "DurationBindingSettings")?;
    // INFERRED: retain simulator scalar defaults, not historical client evidence.
    let settings = BindingSettings {
        enabled: true,
        interval: 1.0,
        modifier: 0.0,
    };
    let reference = state
        .gc
        .alloc_userdata(Userdata::with_metatable(Box::new(settings), metatable));
    state.push(Val::Userdata(reference));
    Ok(1)
}

fn read_settings(state: &LuaState, value: Val) -> LuaResult<&BindingSettings> {
    let Val::Userdata(reference) = value else {
        return Err(runtime_error("duration binding settings expected"));
    };
    state
        .gc
        .userdata
        .get(reference)
        .and_then(|object| object.downcast_ref::<BindingSettings>())
        .ok_or_else(|| runtime_error("duration binding settings expected"))
}

fn read_key(state: &LuaState, index: i32) -> LuaResult<String> {
    String::from_stack(state, index)
}

pub(super) fn read(state: &mut LuaState) -> LuaResult<u32> {
    let settings = read_settings(state, stack_val(state, 1))?;
    let value = match read_key(state, 2)?.as_str() {
        "enabled" => Val::Bool(settings.enabled),
        "updateInterval" => Val::Num(settings.interval),
        "timeModifier" => Val::Num(settings.modifier),
        _ => return Err(runtime_error("unknown duration binding setting")),
    };
    state.push(value);
    Ok(1)
}

fn validate_setting(key: &str, value: Val) -> LuaResult<()> {
    let valid = match (key, value) {
        ("enabled", Val::Bool(_)) => true,
        ("updateInterval", Val::Num(number)) => {
            number.is_finite() && (!cfg!(feature = "retail-12-0-7") || number >= 0.0)
        }
        ("timeModifier", Val::Num(number)) => {
            let accepts_legacy_modifier = !cfg!(feature = "retail-12-0-7");
            accepts_legacy_modifier || matches!(number, 0.0 | 1.0)
        }
        _ => false,
    };
    // INFERRED: finite nonnegative interval; enum values RealTime/BaseTime only.
    if valid {
        Ok(())
    } else {
        Err(runtime_error("invalid duration binding setting"))
    }
}

pub(super) fn write(state: &mut LuaState) -> LuaResult<u32> {
    let key = read_key(state, 2)?;
    let value = unwrap_secret(state, stack_val(state, 3))?;
    validate_setting(&key, value)?;
    let Val::Userdata(reference) = stack_val(state, 1) else {
        return Err(runtime_error("duration binding settings expected"));
    };
    let settings = state
        .gc
        .userdata
        .get_mut(reference)
        .and_then(|object| object.downcast_mut::<BindingSettings>())
        .ok_or_else(|| runtime_error("duration binding settings expected"))?;
    match (key.as_str(), value) {
        ("enabled", Val::Bool(enabled)) => settings.enabled = enabled,
        ("updateInterval", Val::Num(interval)) => settings.interval = interval,
        ("timeModifier", Val::Num(modifier)) => settings.modifier = modifier,
        _ => return Err(runtime_error("invalid duration binding setting")),
    }
    Ok(0)
}

/// Authentication precedes all receiver/type validation, including ignored extras.
pub(super) fn authenticate(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::duration_clock::authenticate_arguments(state)?;
    let count = state.top - state.base;
    for index in 1..=count {
        let value = unwrap_secret(state, stack_val(state, index as i32))?;
        state.push(value);
    }
    Ok(count as u32)
}

pub(super) fn validate_duration(state: &mut LuaState) -> LuaResult<u32> {
    crate::lua_api::globals::lua_duration_object::require_duration(state, 1)?;
    Ok(0)
}

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(super) fn validate_formatter(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    let is_seconds_formatter = crate::c_api::seconds_formatter::is_formatter(state, value)?;
    #[cfg(any(
        feature = "numeric-rule-formatters",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    let is_numeric_rule_formatter =
        crate::c_api::numeric_rule_formatter::is_formatter(state, value);
    #[cfg(not(any(
        feature = "numeric-rule-formatters",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    )))]
    let is_numeric_rule_formatter = false;
    if !is_seconds_formatter && !is_numeric_rule_formatter {
        return Err(runtime_error("NumericFormatter expected"));
    }
    Ok(0)
}

#[cfg(all(
    not(any(feature = "retail-12-0-5", feature = "client-wowforever")),
    any(
        feature = "numeric-rule-formatters",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    )
))]
pub(super) fn validate_formatter(state: &mut LuaState) -> LuaResult<u32> {
    if !crate::c_api::numeric_rule_formatter::is_formatter(state, stack_val(state, 1)) {
        return Err(runtime_error("NumericFormatter expected"));
    }
    Ok(0)
}

#[cfg(not(any(
    feature = "retail-12-0-5",
    feature = "client-wowforever",
    feature = "numeric-rule-formatters",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
)))]
pub(super) fn validate_formatter(_state: &mut LuaState) -> LuaResult<u32> {
    Err(runtime_error("NumericFormatter expected"))
}

pub(super) fn validate_font_string(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::{borrow_state, native_frame_id_from_val};
    use crate::widget::WidgetType;

    let value = stack_val(state, 1);
    #[cfg(feature = "forbidden-aspects")]
    let public = crate::lua_api::script_object_transfer::project_public(state, value);
    #[cfg(not(feature = "forbidden-aspects"))]
    let public = value;
    let id = native_frame_id_from_val(state, public)
        .or_else(|| native_frame_id_from_val(state, value))
        .ok_or_else(|| runtime_error("FontString expected"))?;
    let fully_locked_down = borrow_state(state)?
        .widgets
        .get(id)
        .is_some_and(|frame| frame.is_fully_locked_down());
    if fully_locked_down {
        return Err(runtime_error("Attempt to access fully locked-down object."));
    }
    #[cfg(feature = "forbidden-aspects")]
    if public != value && !rilua::api::state_is_secure(state) {
        return Err(usage_error(
            state,
            1,
            "Attempt to access forbidden object from code tainted by an AddOn - Usage: self:SetFontString(fontString)",
        ));
    }
    crate::c_api::unit_aura_access::ensure_script_object_accessible(state, id)?;
    let sim = borrow_state(state)?;
    let frame = sim
        .widgets
        .get(id)
        .ok_or_else(|| runtime_error("FontString expected"))?;
    if frame.widget_type != WidgetType::FontString {
        return Err(runtime_error("FontString expected"));
    }
    Ok(0)
}

pub(super) fn is_zero(state: &mut LuaState) -> LuaResult<u32> {
    let duration = crate::lua_api::globals::lua_duration_object::require_duration(state, 1)?;
    let value = read_query_value(state, duration, Query::Zero, 0)?;
    state.push(value);
    Ok(1)
}

pub(super) fn has_expired(state: &mut LuaState) -> LuaResult<u32> {
    let duration = crate::lua_api::globals::lua_duration_object::require_duration(state, 1)?;
    let value = read_query_value(state, duration, Query::Expired, 0)?;
    state.push(value);
    Ok(1)
}

/// Read the same host scalar settings and existing live duration-clock producer.
pub(super) fn sample_remaining(state: &mut LuaState) -> LuaResult<u32> {
    let settings = read_settings(state, stack_val(state, 1))?;
    let modifier = settings.modifier as i32;
    let duration = crate::lua_api::globals::lua_duration_object::require_duration(state, 2)?;
    let value = read_query_value(state, duration, Query::Remaining, modifier)?;
    state.push(value);
    Ok(1)
}

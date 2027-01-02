use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use rilua::LuaResult;
#[cfg(any(feature = "client-wowforever", modern_retail_api))]
use rilua::Val;
use rilua::vm::state::LuaState;

pub fn write_cvar(state: &mut LuaState, name: &str, value: &str) -> LuaResult<bool> {
    #[cfg(modern_retail_api)]
    let old_bag_mode = borrow_state(state)?.cvars.get_bool("combinedBags");
    #[cfg(feature = "client-wowforever")]
    let override_change = gamepad_override_change(state, name, value)?;
    let changed = borrow_state(state)?.cvars.get(name).as_deref() != Some(value);
    let accepted = borrow_state_mut(state)?.cvars.set(name, value);
    if accepted {
        run_cvar_callbacks(state, name)?;
        if changed {
            dispatch_cvar_change(state, name, value)?;
        }
        #[cfg(modern_retail_api)]
        dispatch_combined_bags_change(state, name, old_bag_mode)?;
        #[cfg(feature = "client-wowforever")]
        if let Some((event, old, new)) = override_change {
            dispatch_event_now(state, event, &[Val::Num(old), Val::Num(new)])?;
        }
    }
    Ok(accepted)
}

#[cfg(modern_retail_api)]
pub fn dispatch_combined_bags_change(state: &mut LuaState, name: &str, old: bool) -> LuaResult<()> {
    if crate::client_profile::ACTIVE.shares_retail_12_api()
        && name.eq_ignore_ascii_case("combinedBags")
    {
        let new = borrow_state(state)?.cvars.get_bool("combinedBags");
        if old != new {
            dispatch_event_now(state, "USE_COMBINED_BAGS_CHANGED", &[Val::Bool(new)])?;
        }
    }
    Ok(())
}

pub fn run_cvar_callbacks(state: &mut LuaState, name: &str) -> LuaResult<()> {
    // INFERRED: the client builds the book again, and the stock book reads it on this event.
    #[cfg(feature = "client-wowforever")]
    if name.eq_ignore_ascii_case("spellBookHideFutureSpells") {
        dispatch_event_now(state, "SPELLS_CHANGED", &[])?;
    }
    crate::c_api::game_mode_display::cvar_set_callback(state, name)?;
    crate::c_api::restricted_actions::update_forced_cvar(state, name)
}

/// Sent only when the text of the value differs (clean-room answer 413, part 7), with the
/// registered name (answer 515: VERIFIED on Mists, INFERRED on the other clients).
pub fn dispatch_cvar_change(state: &mut LuaState, name: &str, value: &str) -> LuaResult<()> {
    let registered = borrow_state(state)?.cvars.registered_name(name);
    dispatch_cvar_update(state, registered.as_deref().unwrap_or(name), value)
}

pub fn dispatch_cvar_update(state: &mut LuaState, name: &str, value: &str) -> LuaResult<()> {
    let name_arg = create_string(state, name);
    let value_arg = create_string(state, value);
    dispatch_event_now(state, "CVAR_UPDATE", &[name_arg, value_arg])
}

#[cfg(feature = "client-wowforever")]
fn gamepad_override_change(
    state: &LuaState,
    name: &str,
    new: &str,
) -> LuaResult<Option<(&'static str, f64, f64)>> {
    let event = match name.to_ascii_lowercase().as_str() {
        "gamepadpossessbaroverride" => "GAMEPAD_POSSESS_BAR_OVERRIDE_CHANGED",
        "gamepadstancebaroverride" => "GAMEPAD_STANCE_BAR_OVERRIDE_CHANGED",
        _ => return Ok(None),
    };
    let parse = |value: &str| {
        value
            .parse::<f64>()
            .ok()
            .filter(|number| number.is_finite())
            .ok_or_else(|| {
                rilua::runtime_error(format!("{name}: expected numeric override, got {value:?}"))
            })
    };
    let old = borrow_state(state)?.cvars.get(name).ok_or_else(|| {
        rilua::runtime_error(format!("{name}: missing registered override value"))
    })?;
    let old = parse(&old)?;
    let new = parse(new)?;
    Ok((old != new).then_some((event, old, new)))
}

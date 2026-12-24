//! R47/R50 CVar-backed experience-preset selection, Forever/PTR.
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::cvars::CVarStorage;
use crate::lua_api::globals::set_cvar_verb::set_native_cvar;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{stack_val, table_set_rust_fn};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) const CVAR: &str = "hasSelectedExperiencePreset";
const FUNCTION: &str = "SetForeverExperiencePresetPreLogin";
const USAGE: &str = "Usage: C_GameRules.SetForeverExperiencePresetPreLogin(preset)";

pub(crate) fn has_selected(cvars: &CVarStorage) -> LuaResult<bool> {
    Ok(cvars
        .cached_integer_nonzero(CVAR)
        .unwrap_or(ACTIVE == ClientProfile::Ptr))
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        return Ok(());
    }
    let namespace = super::helpers::ensure_namespace(state, "C_GameRules")?;
    table_set_rust_fn(state, namespace, FUNCTION, set_preset)?;
    #[cfg(feature = "client-wowforever")]
    register_forever_observation(state, namespace)?;
    // PTR Mainline/GraphicsOverrides.lua:105 calls the getter. PTR has no observation.
    #[cfg(feature = "client-ptr")]
    table_set_rust_fn(state, namespace, "GetForeverExperiencePreset", no_preset)?;
    let enums = super::helpers::ensure_enum_table(state);
    let presets =
        super::helpers::ensure_paired_table_field(state, enums, "ForeverExperiencePreset")
            .expect("Enum group must have a secure registration peer");
    super::helpers::set_namespace_member(state, presets, "Classic", Val::Num(0.0))
        .expect("Enum group must have a secure registration peer");
    super::helpers::set_namespace_member(state, presets, "Enhanced", Val::Num(1.0))
        .expect("Enum group must have a secure registration peer");
    Ok(())
}

#[cfg(feature = "client-wowforever")]
fn register_forever_observation(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn(
        state,
        namespace,
        "GetForeverExperiencePreset",
        get_observed_preset,
    )?;
    // Forever 70707 GameRulesDocumentation.lua:313–321.
    table_set_rust_fn(
        state,
        namespace,
        "SetForeverExperiencePresetPostLogin",
        set_postlogin_preset,
    )
}

// Forever GameRulesDocumentation.lua:96-103 declares the optional enum.
#[cfg(feature = "client-ptr")]
fn no_preset(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
fn get_observed_preset(state: &mut LuaState) -> LuaResult<u32> {
    let preset = crate::lua_api::methods::borrow_state(state)?
        .game_rules
        .classic_experience_observed;
    state.push(preset.map_or(Val::Nil, |classic| {
        Val::Num(if classic { 0.0 } else { 1.0 })
    }));
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function("SetForeverExperiencePresetObservation", set_observed_preset)
}

#[cfg(feature = "client-wowforever")]
fn set_observed_preset(state: &mut LuaState) -> LuaResult<u32> {
    let preset = match stack_val(state, 1) {
        Val::Nil => None,
        Val::Num(0.0) => Some(true),
        Val::Num(1.0) => Some(false),
        _ => {
            return Err(rilua::runtime_error(
                "A_Admin.SetForeverExperiencePresetObservation: expected Classic, Enhanced or nil",
            ));
        }
    };
    update_observation(state, preset)
}

#[cfg(feature = "client-wowforever")]
fn set_postlogin_preset(state: &mut LuaState) -> LuaResult<u32> {
    let classic = match stack_val(state, 1) {
        Val::Num(0.0) => true,
        Val::Num(1.0) => false,
        _ => {
            return Err(rilua::runtime_error(
                "SetForeverExperiencePresetPostLogin expects Classic or Enhanced",
            ));
        }
    };
    update_observation(state, Some(classic))
}

// INFERRED (R88h92): the selected Preset.lua:61–83 header re-reads the
// observation on the documented synchronous, payload-free event.
#[cfg(feature = "client-wowforever")]
fn update_observation(state: &mut LuaState, preset: Option<bool>) -> LuaResult<u32> {
    let mut host = borrow_state_mut(state)?;
    let changed = host.game_rules.classic_experience_observed != preset;
    host.game_rules.classic_experience_observed = preset;
    drop(host);
    if changed {
        dispatch_event_now(state, "SETTINGS_HEADER_TEXT_UPDATE", &[])?;
    }
    Ok(0)
}

fn argument_error(reason: &str) -> rilua::LuaError {
    rilua::runtime_error(format!("bad argument #1 to '{FUNCTION}' ({reason})"))
}

fn read_preset(state: &LuaState) -> LuaResult<u8> {
    let number = match stack_val(state, 1) {
        Val::Nil => return Err(argument_error(USAGE)),
        Val::Num(number) => number,
        Val::Str(reference) => state
            .gc
            .string_arena
            .get(reference)
            .and_then(|text| super::helpers::parse_numeric_string(text.data()))
            .unwrap_or(0.0),
        _ => 0.0,
    };
    if !number.is_finite() || number < f64::from(i32::MIN) || number > f64::from(i32::MAX) {
        return Err(argument_error(&format!(
            "integer overflow attempting to store {number:.6}"
        )));
    }
    let preset = number.trunc() as i32 as u8;
    if preset > 1 {
        return Err(argument_error(USAGE));
    }
    Ok(preset)
}

fn set_preset(state: &mut LuaState) -> LuaResult<u32> {
    let preset = read_preset(state)?;
    {
        let mut sim = borrow_state_mut(state)?;
        sim.game_rules.experience_preset_changed = true;
        sim.game_rules.classic_experience_chosen = Some(preset == 0);
    }
    // Unknown native refresh and optional server requests are intentionally omitted.
    // No synthetic validation callback or server response is introduced.
    let write_result = set_native_cvar(state, CVAR, "1");
    let login_result = dispatch_event_now(state, "LOGIN_STATE_CHANGED", &[]);
    write_result?;
    login_result?;
    Ok(0)
}

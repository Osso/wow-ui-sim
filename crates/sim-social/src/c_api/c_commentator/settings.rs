//! Commentator settings and directory limits. The settings start with the values of the client and
//! have no gate (VERIFIED: clean-room answer 511). No 3D camera reads them.
use crate::c_api::helpers::register_methods;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
pub(super) use sim_base::c_api::c_commentator::settings::Settings;

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let settings = serde_json::from_str(&json).map_err(|error| runtime_error(error.to_string()))?;
    borrow_state_mut(state)?.commentator_match.settings = settings;
    Ok(0)
}

fn project(state: &mut LuaState, value: impl FnOnce(&Settings) -> Val) -> LuaResult<u32> {
    let result = value(&borrow_state(state)?.commentator_match.settings);
    state.push(result);
    Ok(1)
}

/// The getter and the setter of each numeric setting.
macro_rules! number_settings {
    ($($getter:literal, $setter:literal, $field:ident;)*) => {
        &[$(
            ($getter, |state: &mut LuaState| {
                project(state, |settings| Val::Num(settings.$field))
            }),
            ($setter, |state: &mut LuaState| {
                let value = f64::from_stack(state, 1)?;
                borrow_state_mut(state)?.commentator_match.settings.$field = value;
                Ok(0)
            }),
        )*]
    };
}

const NUMBER_SETTINGS: &[(&str, rilua::RustFn)] = number_settings![
    "GetDistanceBeforeForcedHorizontalConvergence", "SetDistanceBeforeForcedHorizontalConvergence",
        forced_horizontal_convergence_distance;
    "GetDurationToForceHorizontalConvergence", "SetDurationToForceHorizontalConvergence",
        forced_horizontal_convergence_ms;
    "GetExcludeDistance", "SetExcludeDistance", exclude_distance;
    "GetHardlockWeight", "SetHardlockWeight", hardlock_weight;
    "GetHorizontalAngleThresholdToSmooth", "SetHorizontalAngleThresholdToSmooth",
        horizontal_smoothing_angle;
    "GetLookAtLerpAmount", "SetLookAtLerpAmount", look_at_lerp_amount;
    "GetMsToHoldForHorizontalMovement", "SetMsToHoldForHorizontalMovement", horizontal_hold_ms;
    "GetMsToHoldForVerticalMovement", "SetMsToHoldForVerticalMovement", vertical_hold_ms;
    "GetMsToSmoothHorizontalChange", "SetMsToSmoothHorizontalChange", horizontal_smoothing_ms;
    "GetMsToSmoothVerticalChange", "SetMsToSmoothVerticalChange", vertical_smoothing_ms;
    "GetPositionLerpAmount", "SetPositionLerpAmount", position_lerp_amount;
    "GetSoftlockWeight", "SetSoftlockWeight", softlock_weight;
    "GetSpeedFactor", "SetSpeedFactor", speed_factor;
];

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(state, "C_Commentator", NUMBER_SETTINGS)?;
    register_methods(
        state,
        "C_Commentator",
        &[
            ("GetMode", commentator_mode),
            ("GetMaxNumPlayersPerTeam", max_players_per_team),
            ("GetMaxNumTeams", max_teams),
            ("GetNumMaps", map_count),
            ("GetCameraCollision", camera_collision),
            ("SetCameraCollision", set_camera_collision),
            ("GetSmoothFollowTransitioning", smooth_follow),
            ("SetSmoothFollowTransitioning", set_smooth_follow),
            ("IsUsingSmartCamera", use_smart_camera),
            ("SetUseSmartCamera", set_use_smart_camera),
            ("IsSmartCameraLocked", smart_camera_locked),
            ("SetSmartCameraLocked", set_smart_camera_locked),
        ],
    )
}

fn commentator_mode(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |settings| Val::Num(f64::from(settings.mode)))
}

fn max_players_per_team(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |settings| {
        Val::Num(f64::from(settings.max_players_per_team))
    })
}

fn max_teams(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |settings| Val::Num(f64::from(settings.max_teams)))
}

fn map_count(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |settings| Val::Num(f64::from(settings.map_count)))
}

fn camera_collision(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |settings| Val::Bool(settings.camera_collision))
}

/// A spectator's setting: without the spectator context the call changes nothing.
fn set_spectator_flag(state: &mut LuaState, write: fn(&mut Settings, bool)) -> LuaResult<u32> {
    let value = bool::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if sim.spectating {
        write(&mut sim.commentator_match.settings, value);
    }
    Ok(0)
}

fn set_camera_collision(state: &mut LuaState) -> LuaResult<u32> {
    set_spectator_flag(state, |settings, value| settings.camera_collision = value)
}

fn set_smooth_follow(state: &mut LuaState) -> LuaResult<u32> {
    set_spectator_flag(state, |settings, value| settings.smooth_follow = value)
}

fn smooth_follow(state: &mut LuaState) -> LuaResult<u32> {
    if !borrow_state(state)?.spectating {
        return Ok(0);
    }
    project(state, |settings| Val::Bool(settings.smooth_follow))
}

fn use_smart_camera(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |settings| Val::Bool(settings.use_smart_camera))
}

/// A change from off to on also clears the lock.
fn set_use_smart_camera(state: &mut LuaState) -> LuaResult<u32> {
    let is_used = bool::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let settings = &mut sim.commentator_match.settings;
    if is_used && !settings.use_smart_camera {
        settings.smart_camera_locked = false;
    }
    settings.use_smart_camera = is_used;
    Ok(0)
}

fn smart_camera_locked(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |settings| Val::Bool(settings.smart_camera_locked))
}

fn set_smart_camera_locked(state: &mut LuaState) -> LuaResult<u32> {
    let is_locked = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .commentator_match
        .settings
        .smart_camera_locked = is_locked;
    Ok(0)
}

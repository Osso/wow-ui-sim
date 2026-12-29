//! Commentator settings and directory limits. The settings start with the values of the client and
//! have no gate (VERIFIED: clean-room answer 511). No 3D camera reads them.
use super::{borrow_state_mut, project, read_input, register_methods};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Debug, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct CommentatorReadings {
    mode: i32,
    forced_horizontal_convergence_distance: f64,
    forced_horizontal_convergence_ms: f64,
    exclude_distance: f64,
    hardlock_weight: f64,
    horizontal_smoothing_angle: f64,
    look_at_lerp_amount: f64,
    max_players_per_team: u32,
    max_teams: u32,
    horizontal_hold_ms: f64,
    vertical_hold_ms: f64,
    horizontal_smoothing_ms: f64,
    vertical_smoothing_ms: f64,
    map_count: u32,
    position_lerp_amount: f64,
    softlock_weight: f64,
    speed_factor: f64,
    camera_collision: bool,
    smooth_follow: bool,
    use_smart_camera: bool,
    smart_camera_locked: bool,
}

impl Default for CommentatorReadings {
    fn default() -> Self {
        Self {
            mode: 0,
            forced_horizontal_convergence_distance: 8.0,
            forced_horizontal_convergence_ms: 2_000.0,
            exclude_distance: 0.0,
            hardlock_weight: 0.0,
            horizontal_smoothing_angle: std::f64::consts::FRAC_1_SQRT_2,
            look_at_lerp_amount: 0.04,
            max_players_per_team: 0,
            max_teams: 0,
            horizontal_hold_ms: 500.0,
            vertical_hold_ms: 500.0,
            horizontal_smoothing_ms: 4_000.0,
            vertical_smoothing_ms: 2_000.0,
            map_count: 0,
            position_lerp_amount: 0.04,
            softlock_weight: 0.0,
            speed_factor: 1.0,
            camera_collision: true,
            smooth_follow: false,
            use_smart_camera: true,
            smart_camera_locked: false,
        }
    }
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let readings = read_input(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .commentator_readings = readings;
    Ok(0)
}

/// The getter and the setter of each numeric setting.
macro_rules! number_settings {
    ($($getter:literal, $setter:literal, $field:ident;)*) => {
        &[$(
            ($getter, |state: &mut LuaState| {
                project(state, |o| Val::Num(o.commentator_readings.$field))
            }),
            ($setter, |state: &mut LuaState| {
                let value = f64::from_stack(state, 1)?;
                borrow_state_mut(state)?.scenario_observations.commentator_readings.$field = value;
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
    project(state, |o| Val::Num(f64::from(o.commentator_readings.mode)))
}

fn max_players_per_team(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(f64::from(o.commentator_readings.max_players_per_team))
    })
}

fn max_teams(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(f64::from(o.commentator_readings.max_teams))
    })
}

fn map_count(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(f64::from(o.commentator_readings.map_count))
    })
}

fn camera_collision(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(o.commentator_readings.camera_collision)
    })
}

/// A spectator's setting: without the spectator context the call changes nothing.
fn set_spectator_flag(
    state: &mut LuaState,
    write: fn(&mut CommentatorReadings, bool),
) -> LuaResult<u32> {
    let value = bool::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if sim.spectating {
        write(&mut sim.scenario_observations.commentator_readings, value);
    }
    Ok(0)
}

fn set_camera_collision(state: &mut LuaState) -> LuaResult<u32> {
    set_spectator_flag(state, |readings, value| readings.camera_collision = value)
}

fn set_smooth_follow(state: &mut LuaState) -> LuaResult<u32> {
    set_spectator_flag(state, |readings, value| readings.smooth_follow = value)
}

fn smooth_follow(state: &mut LuaState) -> LuaResult<u32> {
    if !borrow_state(state)?.spectating {
        return Ok(0);
    }
    project(state, |o| Val::Bool(o.commentator_readings.smooth_follow))
}

fn use_smart_camera(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(o.commentator_readings.use_smart_camera)
    })
}

/// A change from off to on also clears the lock.
fn set_use_smart_camera(state: &mut LuaState) -> LuaResult<u32> {
    let is_used = bool::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let readings = &mut sim.scenario_observations.commentator_readings;
    if is_used && !readings.use_smart_camera {
        readings.smart_camera_locked = false;
    }
    readings.use_smart_camera = is_used;
    Ok(0)
}

fn smart_camera_locked(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(o.commentator_readings.smart_camera_locked)
    })
}

fn set_smart_camera_locked(state: &mut LuaState) -> LuaResult<u32> {
    let is_locked = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .scenario_observations
        .commentator_readings
        .smart_camera_locked = is_locked;
    Ok(0)
}

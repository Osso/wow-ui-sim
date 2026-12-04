//! Supplied commentator movement settings and directory limits, not a 3D camera model.
use super::{borrow_state_mut, project, read_input, register_methods};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Debug, Default, serde::Deserialize)]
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
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let readings = read_input(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .commentator_readings = readings;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Retail and Forever CommentatorFrameDocumentation.lua:471.
    register_methods(state, "C_Commentator", &[("GetMode", commentator_mode)])?;
    register_motion(state)?;
    register_timing(state)?;
    register_directory(state)
}

fn register_motion(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_Commentator",
        &[
            // Retail CommentatorFrameDocumentation.lua:331; Forever CommentatorFrameDocumentation.lua:331.
            (
                "GetDistanceBeforeForcedHorizontalConvergence",
                forced_horizontal_convergence_distance,
            ),
            // Retail CommentatorFrameDocumentation.lua:340; Forever CommentatorFrameDocumentation.lua:340.
            (
                "GetDurationToForceHorizontalConvergence",
                forced_horizontal_convergence_ms,
            ),
            // Retail CommentatorFrameDocumentation.lua:349; Forever CommentatorFrameDocumentation.lua:349.
            ("GetExcludeDistance", exclude_distance),
            // Retail CommentatorFrameDocumentation.lua:358; Forever CommentatorFrameDocumentation.lua:358.
            ("GetHardlockWeight", hardlock_weight),
            // Retail CommentatorFrameDocumentation.lua:367; Forever CommentatorFrameDocumentation.lua:367.
            (
                "GetHorizontalAngleThresholdToSmooth",
                horizontal_smoothing_angle,
            ),
            // Retail CommentatorFrameDocumentation.lua:414; Forever CommentatorFrameDocumentation.lua:414.
            ("GetLookAtLerpAmount", look_at_lerp_amount),
        ],
    )
}

fn register_timing(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_Commentator",
        &[
            // Retail CommentatorFrameDocumentation.lua:479; Forever CommentatorFrameDocumentation.lua:479.
            ("GetMsToHoldForHorizontalMovement", horizontal_hold_ms),
            // Retail CommentatorFrameDocumentation.lua:488; Forever CommentatorFrameDocumentation.lua:488.
            ("GetMsToHoldForVerticalMovement", vertical_hold_ms),
            // Retail CommentatorFrameDocumentation.lua:497; Forever CommentatorFrameDocumentation.lua:497.
            ("GetMsToSmoothHorizontalChange", horizontal_smoothing_ms),
            // Retail CommentatorFrameDocumentation.lua:506; Forever CommentatorFrameDocumentation.lua:506.
            ("GetMsToSmoothVerticalChange", vertical_smoothing_ms),
            // Retail CommentatorFrameDocumentation.lua:828; Forever CommentatorFrameDocumentation.lua:828.
            ("GetPositionLerpAmount", position_lerp_amount),
            // Retail CommentatorFrameDocumentation.lua:847; Forever CommentatorFrameDocumentation.lua:847.
            ("GetSoftlockWeight", softlock_weight),
            // Retail CommentatorFrameDocumentation.lua:856; Forever CommentatorFrameDocumentation.lua:856.
            ("GetSpeedFactor", speed_factor),
        ],
    )
}

fn forced_horizontal_convergence_distance(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(
            o.commentator_readings
                .forced_horizontal_convergence_distance,
        )
    })
}

fn forced_horizontal_convergence_ms(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(o.commentator_readings.forced_horizontal_convergence_ms)
    })
}

fn exclude_distance(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| Val::Num(o.commentator_readings.exclude_distance))
}

fn hardlock_weight(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| Val::Num(o.commentator_readings.hardlock_weight))
}

fn horizontal_smoothing_angle(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(o.commentator_readings.horizontal_smoothing_angle)
    })
}

fn look_at_lerp_amount(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(o.commentator_readings.look_at_lerp_amount)
    })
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

fn horizontal_hold_ms(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(o.commentator_readings.horizontal_hold_ms)
    })
}

fn vertical_hold_ms(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| Val::Num(o.commentator_readings.vertical_hold_ms))
}

fn horizontal_smoothing_ms(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(o.commentator_readings.horizontal_smoothing_ms)
    })
}

fn vertical_smoothing_ms(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(o.commentator_readings.vertical_smoothing_ms)
    })
}

fn map_count(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(f64::from(o.commentator_readings.map_count))
    })
}

fn position_lerp_amount(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(o.commentator_readings.position_lerp_amount)
    })
}

fn softlock_weight(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| Val::Num(o.commentator_readings.softlock_weight))
}

fn speed_factor(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| Val::Num(o.commentator_readings.speed_factor))
}

fn register_directory(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_Commentator",
        &[
            // Retail CommentatorFrameDocumentation.lua:452; Forever CommentatorFrameDocumentation.lua:452.
            ("GetMaxNumPlayersPerTeam", max_players_per_team),
            // Retail CommentatorFrameDocumentation.lua:461; Forever CommentatorFrameDocumentation.lua:461.
            ("GetMaxNumTeams", max_teams),
            // Retail CommentatorFrameDocumentation.lua:515; Forever CommentatorFrameDocumentation.lua:515.
            ("GetNumMaps", map_count),
        ],
    )
}

fn commentator_mode(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| Val::Num(f64::from(o.commentator_readings.mode)))
}

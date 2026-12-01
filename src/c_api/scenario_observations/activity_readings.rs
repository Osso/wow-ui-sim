//! Host-supplied activity readings; no unsupplied native policy is inferred.
use super::minimap_presentation::{read_display_flag, supports_minimap_display_controls};
use super::{borrow_state_mut, project, read_input, register_methods};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ActivityReadings {
    arena_currency_limit: f64,
    barber_preview_cost: f64,
    challenge_start_time: f64,
    pvp_match_bracket: f64,
    pvp_match_duration: f64,
    guild_reputation_expiration: Option<f64>,
    draw_minimap_ground_textures: Option<bool>,
    force_minimap_ground_textures: bool,
    at_stable_master: bool,
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let readings = read_input(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .activity_readings = readings;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_container(state)?;
    register_barbershop(state)?;
    register_challengemode(state)?;
    register_pvp(state)?;
    register_reputation(state)?;
    register_minimap(state)?;
    register_stableinfo(state)?;
    Ok(())
}

fn register_container(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_Container",
        &[
            // Retail ContainerDocumentation.lua:354; Forever ContainerDocumentation.lua:354.
            ("GetMaxArenaCurrency", arena_currency_limit),
        ],
    )
}

fn register_barbershop(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_BarberShop",
        &[
            // Retail BarberShopDocumentation.lua:62; Forever BarberShopDocumentation.lua:62.
            ("GetCurrentCost", barber_preview_cost),
        ],
    )
}

fn register_challengemode(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_ChallengeMode",
        &[
            // Retail ChallengeModeInfoDocumentation.lua:254; Forever ChallengeModeInfoDocumentation.lua:254.
            ("GetStartTime", challenge_start_time),
        ],
    )
}

fn register_pvp(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_PvP",
        &[
            // Retail PvpInfoDocumentation.lua:117; Forever PvpInfoDocumentation.lua:117.
            ("GetActiveMatchBracket", pvp_match_bracket),
            // Retail PvpInfoDocumentation.lua:126; Forever PvpInfoDocumentation.lua:126.
            ("GetActiveMatchDuration", pvp_match_duration),
        ],
    )
}

fn register_reputation(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_Reputation",
        &[
            // Retail ReputationInfoDocumentation.lua:107; Forever ReputationInfoDocumentation.lua:107.
            ("GetGuildRepExpirationTime", guild_reputation_expiration),
        ],
    )
}

fn register_minimap(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_Minimap",
        &[
            // Retail MinimapDocumentation.lua:42; Forever MinimapDocumentation.lua:42.
            ("GetDrawGroundTextures", draw_minimap_ground_textures),
        ],
    )?;
    if supports_minimap_display_controls() {
        // Retail and Forever MinimapDocumentation.lua:202–211.
        register_methods(
            state,
            "C_Minimap",
            &[("SetDrawGroundTextures", set_draw_ground_textures)],
        )?;
    }
    Ok(())
}

fn register_stableinfo(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_StableInfo",
        &[
            // Retail StableInfoDocumentation.lua:89; Forever StableInfoDocumentation.lua:111.
            ("IsAtStableMaster", at_stable_master),
        ],
    )
}

fn arena_currency_limit(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(o.activity_readings.arena_currency_limit)
    })
}

fn barber_preview_cost(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| Val::Num(o.activity_readings.barber_preview_cost))
}

fn challenge_start_time(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(o.activity_readings.challenge_start_time)
    })
}

fn pvp_match_bracket(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| Val::Num(o.activity_readings.pvp_match_bracket))
}

fn pvp_match_duration(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| Val::Num(o.activity_readings.pvp_match_duration))
}

fn guild_reputation_expiration(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        o.activity_readings
            .guild_reputation_expiration
            .map_or(Val::Nil, Val::Num)
    })
}

fn draw_minimap_ground_textures(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        let readings = &o.activity_readings;
        let requested = readings
            .draw_minimap_ground_textures
            .unwrap_or_else(supports_minimap_display_controls);
        let force_draw =
            supports_minimap_display_controls() && readings.force_minimap_ground_textures;
        Val::Bool(requested || force_draw)
    })
}

fn set_draw_ground_textures(state: &mut LuaState) -> LuaResult<u32> {
    let draw = read_display_flag(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .activity_readings
        .draw_minimap_ground_textures = Some(draw);
    Ok(0)
}

fn at_stable_master(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| Val::Bool(o.activity_readings.at_stable_master))
}

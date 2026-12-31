//! Profile-cached dungeon score rarity colors.
use crate::c_api::global_val;
#[cfg(not(feature = "client-wowforever"))]
use crate::dungeon_score_rarity_runtime::{self, Family};
use crate::lua_api::methods::{borrow_state, call_function_state};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::table_security::unwrap_secret;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(feature = "client-wowforever")]
    return register_forever(state);
    #[cfg(not(feature = "client-wowforever"))]
    register_cached_rarity(state)
}

#[cfg(not(feature = "client-wowforever"))]
fn register_cached_rarity(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    ) {
        return Ok(());
    }
    let namespace = super::ensure_namespace(state, "C_ChallengeMode")?;
    for (name, f) in [
        (
            "GetDungeonScoreRarityColor",
            overall as rilua::vm::closure::RustFn,
        ),
        (
            "GetSpecificDungeonOverallScoreRarityColor",
            dungeon as rilua::vm::closure::RustFn,
        ),
        (
            "GetSpecificDungeonScoreRarityColor",
            run as rilua::vm::closure::RustFn,
        ),
        (
            "GetKeystoneLevelRarityColor",
            level as rilua::vm::closure::RustFn,
        ),
    ] {
        table_set_rust_fn_static(state, namespace, name, f)?;
    }
    Ok(())
}
#[cfg(not(feature = "client-wowforever"))]
fn overall(s: &mut LuaState) -> LuaResult<u32> {
    result(s, Family::Overall)
}
#[cfg(not(feature = "client-wowforever"))]
fn dungeon(s: &mut LuaState) -> LuaResult<u32> {
    result(s, Family::Dungeon)
}
#[cfg(not(feature = "client-wowforever"))]
fn run(s: &mut LuaState) -> LuaResult<u32> {
    result(s, Family::Run)
}
#[cfg(not(feature = "client-wowforever"))]
fn level(s: &mut LuaState) -> LuaResult<u32> {
    result(s, Family::Level)
}
#[cfg(not(feature = "client-wowforever"))]
fn result(state: &mut LuaState, family: Family) -> LuaResult<u32> {
    let Val::Num(score) = unwrap_secret(state, stack_val(state, 1))? else {
        return Err(runtime_error("expected number as argument 1"));
    };
    let color = {
        let sim = borrow_state(state)?;
        dungeon_score_rarity_runtime::color(score, family, &sim.passed_time_events)
            .map_err(runtime_error)?
    };
    push_color(state, color)
}

fn push_color(state: &mut LuaState, color: Option<(f64, f64, f64)>) -> LuaResult<u32> {
    let Some((r, g, b)) = color else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let create_color = global_val(state, "CreateColor");
    let color = call_function_state(
        state,
        create_color,
        &[Val::Num(r), Val::Num(g), Val::Num(b), Val::Num(1.0)],
    )?;
    state.push(color);
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
fn register_forever(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_ChallengeMode")?;
    for (name, function) in [
        (
            "GetDungeonScoreRarityColor",
            supplied_rarity as rilua::RustFn,
        ),
        ("GetSpecificDungeonOverallScoreRarityColor", unknown_rarity),
        ("GetSpecificDungeonScoreRarityColor", unknown_rarity),
        ("GetKeystoneLevelRarityColor", unknown_rarity),
    ] {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

/// Forever publishes no color steps for a dungeon, a run or a keystone level.
#[cfg(feature = "client-wowforever")]
fn unknown_rarity(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Num(_) = unwrap_secret(state, stack_val(state, 1))? else {
        return Err(runtime_error("expected number as argument 1"));
    };
    push_color(state, None)
}

#[cfg(feature = "client-wowforever")]
fn supplied_rarity(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Num(score) = unwrap_secret(state, stack_val(state, 1))? else {
        return Err(runtime_error("expected number as argument 1"));
    };
    let color = if score.is_finite() && score >= 0.0 {
        let sim = borrow_state(state)?;
        sim.scenario_observations
            .dungeon_score_color_bands
            .range(..=score as u32)
            .next_back()
            .map(|(_, &[r, g, b])| {
                (
                    f64::from(r) / 255.0,
                    f64::from(g) / 255.0,
                    f64::from(b) / 255.0,
                )
            })
    } else {
        None
    };
    push_color(state, color)
}

#[cfg(feature = "client-wowforever")]
pub(super) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function("SetDungeonScoreColorBands", supply_bands)
}

#[cfg(feature = "client-wowforever")]
fn supply_bands(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::borrow_state_mut;
    use crate::lua_bridge::FromStack;
    let json = String::from_stack(state, 1)?;
    let bands = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("SetDungeonScoreColorBands: {error}")))?;
    borrow_state_mut(state)?
        .scenario_observations
        .dungeon_score_color_bands = bands;
    Ok(0)
}

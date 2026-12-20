//! Explicit War Mode inputs, independent of generic PvP and active phase state.

use crate::{lua_api::methods::borrow_state, lua_bridge::table_set_rust_fn_static};
use rilua::{LuaResult, Val, vm::gc::arena::GcRef, vm::state::LuaState, vm::table::Table};

pub use crate::lua_api::state_types::data::pvp_fields::WarModeState;

pub(crate) const TALENT_UNLOCK_LEVEL: i32 = 20;

pub(crate) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if !cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )) {
        return Ok(());
    }
    table_set_rust_fn_static(state, ns, "IsWarModeDesired", is_war_mode_desired)?;
    if ACTIVE != ClientProfile::WowForever {
        table_set_rust_fn_static(
            state,
            ns,
            "GetWarModeRewardBonus",
            get_war_mode_reward_bonus,
        )?;
    }
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        register_controls(state, ns)?;
    }
    Ok(())
}

// Retail and Forever PvpInfoDocumentation.lua:11,76,91,1125,1216,1265.
fn register_controls(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        ("ArePvpTalentsUnlocked", talents_unlocked as rilua::RustFn),
        ("CanToggleWarMode", can_toggle),
        ("CanToggleWarModeInArea", can_toggle_in_area),
        ("IsWarModeActive", active),
        ("SetWarModeDesired", set_desired),
        ("ToggleWarMode", toggle),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    Ok(())
}

fn unlocked(sim: &crate::lua_api::state::SimState) -> bool {
    sim.player.present && sim.player.level >= TALENT_UNLOCK_LEVEL
}

fn eligible(sim: &crate::lua_api::state::SimState, enable: bool) -> bool {
    // INFERRED: enabling requires a designated area; disabling also permits a rest area.
    let area_allows = sim.war_mode.toggle_area || (!enable && sim.player.is_resting);
    unlocked(sim)
        && area_allows
        && !sim.player.in_combat
        && !sim.world.in_instance
        && !sim.has_active_delve
}

fn talents_unlocked(state: &mut LuaState) -> LuaResult<u32> {
    let value = unlocked(&*borrow_state(state)?);
    state.push(Val::Bool(value));
    Ok(1)
}

fn can_toggle(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let enable = bool::from_stack(state, 1)?;
    let value = eligible(&*borrow_state(state)?, enable);
    state.push(Val::Bool(value));
    Ok(1)
}

fn can_toggle_in_area(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.war_mode.toggle_area;
    state.push(Val::Bool(value));
    Ok(1)
}

fn active(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.war_mode.active;
    state.push(Val::Bool(value));
    Ok(1)
}

fn toggle(state: &mut LuaState) -> LuaResult<u32> {
    request_desired(state, None)
}

fn set_desired(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let enable = bool::from_stack(state, 1)?;
    request_desired(state, Some(enable))
}

// Clean-room 2026-12-20 item 17: both setters check the requested direction.
// Neither setter publishes PLAYER_FLAGS_CHANGED; the host observation does.
fn request_desired(state: &mut LuaState, enable: Option<bool>) -> LuaResult<u32> {
    if crate::lua_api::globals::real::protected_globals::refuse_tainted_caller(state)? {
        return Ok(0);
    }
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    let enable = enable.unwrap_or(!sim.war_mode.desired);
    if eligible(&sim, enable) {
        sim.war_mode.desired = enable;
    }
    Ok(0)
}

fn notify(state: &mut LuaState) -> LuaResult<u32> {
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "PLAYER_FLAGS_CHANGED",
        &[],
    )?;
    Ok(0)
}

pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        return builder.set_function("SetWarModeObservation", supply);
    }
    Ok(builder)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let toggle_area = bool::from_stack(state, 1)?;
    let active = bool::from_stack(state, 2)?;
    let desired = bool::from_stack(state, 3)?;
    {
        let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
        sim.war_mode.toggle_area = toggle_area;
        sim.war_mode.active = active;
        sim.war_mode.desired = desired;
    }
    notify(state)
}

fn is_war_mode_desired(state: &mut LuaState) -> LuaResult<u32> {
    let desired = borrow_state(state)?.war_mode.desired;
    state.push(Val::Bool(desired));
    Ok(1)
}

fn get_war_mode_reward_bonus(state: &mut LuaState) -> LuaResult<u32> {
    let reward_bonus = borrow_state(state)?.war_mode.reward_bonus;
    state.push(Val::Num(reward_bonus));
    Ok(1)
}

impl Default for WarModeState {
    fn default() -> Self {
        Self {
            desired: false,
            active: false,
            toggle_area: false,
            // Preserve the existing simulator reward getter's 10-percent baseline.
            // This is compatibility policy, not a native reward/default claim.
            reward_bonus: 10.0,
        }
    }
}

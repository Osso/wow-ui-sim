//! Retail Evoker Essence. Producer inputs: R88h154 and Retail 70783 PowerType row 130.
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::{PlayerState, SecondaryPowerState};
use crate::lua_api::state_types::PowerRegen;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) const POWER_TYPE: i32 = 19;
const EVOKER_CLASS_ID: i32 = 13;
const BASE_PIPS: i32 = 5;
const BASE_REGEN: f64 = 0.2;
const PARTIAL_SCALE: f64 = 1000.0;

pub(crate) fn seed_class_pool(player: &mut PlayerState) {
    if player.class_index == EVOKER_CLASS_ID {
        player
            .secondary_powers
            .entry(POWER_TYPE)
            .or_insert(SecondaryPowerState {
                current: BASE_PIPS,
                max: BASE_PIPS,
            });
    }
}

pub(crate) fn default_regen(player: &PlayerState, power: i32) -> PowerRegen {
    if power == POWER_TYPE && player.class_index == EVOKER_CLASS_ID {
        PowerRegen {
            base: BASE_REGEN,
            casting: BASE_REGEN,
        }
    } else {
        PowerRegen::default()
    }
}

pub(crate) fn partial_power(state: &mut LuaState) -> LuaResult<u32> {
    // Retail UnitDocumentation.lua:2528–2544; raw pip units from EssenceFramePlayer.lua:23–24.
    #[cfg(feature = "retail-12-0-7")]
    let unit = crate::lua_api::unsupported_unit_inputs::authenticate_unit_arguments(state)?;
    #[cfg(not(feature = "retail-12-0-7"))]
    let unit = String::from_stack(state, 1)?;
    let power = Option::<i32>::from_stack(state, 2)?;
    let _unmodified = Option::<bool>::from_stack(state, 3)?;
    let partial = read_partial_power(state, &unit, power)?;
    state.push(Val::Num(partial));
    Ok(super::unit_secret_predicates::finish_power(
        state, &unit, power, 1,
    ))
}

fn read_partial_power(state: &LuaState, unit: &str, power: Option<i32>) -> LuaResult<f64> {
    let sim = borrow_state(state)?;
    let player = &sim.player;
    let unit = crate::lua_api::globals::unit_api::canonical_unit(&sim, unit);
    let is_essence = power.unwrap_or(player.power_type) == POWER_TYPE;
    if !matches!(unit, "player" | "self") || !player.present || !is_essence {
        return Ok(0.0);
    }
    #[cfg(feature = "retail-12-0-7")]
    if sim.unsupported_unit_tokens.contains(unit) {
        return Ok(0.0);
    }
    Ok((player.essence_fraction * PARTIAL_SCALE).floor())
}

pub(crate) fn supply_pips(state: &mut LuaState, current: i32, max: i32) -> LuaResult<u32> {
    if max < 0 || !(0..=max).contains(&current) {
        return Err(rilua::runtime_error(
            "Essence requires 0 <= current <= maximum",
        ));
    }
    let (max_changed, current_changed) = store_pips(state, current, max)?;
    if max_changed {
        fire_power_event(state, "UNIT_MAXPOWER")?;
    }
    if current_changed {
        fire_power_event(state, "UNIT_POWER_UPDATE")?;
        fire_power_event(state, "UNIT_POWER_FREQUENT")?;
    }
    Ok(0)
}

/// Returns whether the maximum and the count changed.
fn store_pips(state: &mut LuaState, current: i32, max: i32) -> LuaResult<(bool, bool)> {
    let mut sim = borrow_state_mut(state)?;
    sim.player.essence_fraction = 0.0;
    let previous = sim
        .player
        .secondary_powers
        .insert(POWER_TYPE, SecondaryPowerState { current, max });
    let max_changed = previous.as_ref().is_none_or(|pool| pool.max != max);
    let current_changed = previous.map_or(0, |pool| pool.current) != current;
    if max_changed || current_changed {
        sim.usability_watch.mark_dirty();
    }
    Ok((max_changed, current_changed))
}

pub(crate) fn tick(state: &mut LuaState, elapsed: f64) -> LuaResult<()> {
    let (changed, full) = {
        let mut sim = borrow_state_mut(state)?;
        let changed = advance_pips(&mut sim.player, elapsed);
        if changed {
            sim.usability_watch.mark_dirty();
        }
        let pool = sim.player.secondary_powers.get(&POWER_TYPE);
        (changed, pool.is_some_and(|pool| pool.current == pool.max))
    };
    if !changed {
        return Ok(());
    }
    // VERIFIED on the client's power writers (answer 186): a value at a bound also updates.
    if full {
        fire_power_event(state, "UNIT_POWER_UPDATE")?;
    }
    fire_power_event(state, "UNIT_POWER_FREQUENT")
}

fn advance_pips(player: &mut PlayerState, elapsed: f64) -> bool {
    let rates = player
        .power_regen
        .get(&POWER_TYPE)
        .copied()
        .unwrap_or_else(|| default_regen(player, POWER_TYPE));
    let rate = if player.in_combat {
        rates.casting
    } else {
        rates.base
    };
    let Some(pool) = player.secondary_powers.get_mut(&POWER_TYPE) else {
        return false;
    };
    let missing = pool.max - pool.current;
    if missing <= 0 || rate <= 0.0 || elapsed <= 0.0 {
        return false;
    }
    let progress = (player.essence_fraction + elapsed * rate).min(f64::from(missing));
    let completed = progress.floor() as i32;
    pool.current += completed;
    player.essence_fraction = progress - f64::from(completed);
    completed != 0
}

fn fire_power_event(state: &mut LuaState, event: &str) -> LuaResult<()> {
    let unit = Val::Str(state.gc.intern_string(b"player"));
    let token = Val::Str(state.gc.intern_string(b"ESSENCE"));
    dispatch_event_now(state, event, &[unit, token])
}

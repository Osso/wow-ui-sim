//! Death Knight rune recharge for the Retail and Mists rune frames and the Forever Paper Doll.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

const DEATH_KNIGHT: i32 = 6;
const RUNE_COUNT: usize = 6;
const PARALLEL_RECHARGES: usize = 3;

#[derive(Clone, Copy)]
struct Recharge {
    start: f64,
    duration: f64,
}

impl Recharge {
    fn deadline(self) -> f64 {
        self.start + self.duration
    }
}

#[derive(Default)]
pub(crate) struct Runes {
    slots: [Option<Recharge>; RUNE_COUNT],
    lane_ends: [f64; PARALLEL_RECHARGES],
}

impl Runes {
    fn schedule(&mut self, index: usize, now: f64, duration: f64) -> LuaResult<()> {
        if self.slots[index].is_some() {
            return Err(runtime_error("the rune has not recharged"));
        }
        let lane_end = self.lane_end(index);
        let recharge = Recharge {
            start: now.max(*lane_end),
            duration,
        };
        *lane_end = recharge.deadline();
        self.slots[index] = Some(recharge);
        Ok(())
    }

    /// The time when a recharge of this rune can start: a rune waits for the other rune of its pair.
    #[cfg(classic_client_api)]
    fn lane_end(&mut self, index: usize) -> &mut f64 {
        &mut self.lane_ends[index / 2]
    }

    /// The time when a recharge can start: any three runes recharge at once.
    #[cfg(modern_retail_api)]
    fn lane_end(&mut self, _index: usize) -> &mut f64 {
        self.lane_ends
            .iter_mut()
            .min_by(|a, b| a.total_cmp(b))
            .unwrap()
    }

    fn clear_due(&mut self, now: f64) -> [bool; RUNE_COUNT] {
        std::array::from_fn(|index| {
            let slot = &mut self.slots[index];
            let due = slot.is_some_and(|recharge| recharge.deadline() <= now);
            if due {
                *slot = None;
            }
            due
        })
    }
}

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetRuneCooldown", rune_cooldown)?;
    #[cfg(classic_client_api)]
    LuaApiMut::register_function(lua, "GetRuneType", rune_type)?;
    #[cfg(modern_retail_api)]
    LuaApiMut::register_function(lua, "GetRuneCount", rune_count)?;
    Ok(())
}

/// 1 Blood, 2 Frost, 3 Unholy (`Blizzard_UnitFrame/Classic/RuneFrame_Shared.lua:6`).
/// INFERRED: `Cata/RuneFrame.xml` shows the slots as 1, 2, 5, 6, 3, 4, which is Blood, Frost, Unholy.
/// Death runes are not modeled.
#[cfg(classic_client_api)]
fn rune_type(state: &mut LuaState) -> LuaResult<u32> {
    const PAIR_TYPES: [f64; RUNE_COUNT / 2] = [1.0, 3.0, 2.0];
    let is_death_knight = borrow_state(state)?.player.class_index == DEATH_KNIGHT;
    let kind = read_index(state)?
        .filter(|_| is_death_knight)
        .map_or(Val::Nil, |index| Val::Num(PAIR_TYPES[index / 2]));
    state.push(kind);
    Ok(1)
}

// PlayerScriptDocumentation.lua:1015 (Retail, Forever): rune kind 1 Blood,
// 2 Unholy, 3 Frost. INFERRED: counts from the same slot model as
// GetRuneCooldown; a non-Death-Knight or invalid kind reads no runes / none.
#[cfg(modern_retail_api)]
fn rune_count(state: &mut LuaState) -> LuaResult<u32> {
    let kind = f64::from_stack(state, 1)?;
    if kind.fract() != 0.0 || !(1.0..=3.0).contains(&kind) {
        return Ok(0);
    }
    let total = {
        let sim = borrow_state(state)?;
        if sim.player.class_index != DEATH_KNIGHT {
            0.0
        } else {
            ready_kind_count(&sim, kind as i32)
        }
    };
    state.push(Val::Num(total));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn ready_kind_count(sim: &crate::lua_api::state::SimState, kind: i32) -> f64 {
    let now = sim.clock_elapsed().as_secs_f64();
    // INFERRED defaults: Blood 2, Unholy 1, Frost 3 for a ready Death Knight;
    // per-kind reduction while a same-kind rune recharges is UNKNOWN, so only
    // fully-ready Death Knights report totals.
    let ready = sim
        .runes
        .slots
        .iter()
        .all(|slot| slot.map_or(true, |recharge| recharge.deadline() <= now));
    if !ready {
        return 0.0;
    }
    match kind {
        1 => 2.0,
        2 => 1.0,
        _ => 3.0,
    }
}

fn read_index(state: &LuaState) -> LuaResult<Option<usize>> {
    let slot = f64::from_stack(state, 1)?;
    let valid = slot.fract() == 0.0 && (1.0..=RUNE_COUNT as f64).contains(&slot);
    Ok(valid.then(|| slot as usize - 1))
}

fn rune_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = read_index(state)? else {
        return Ok(0);
    };
    let recharge = {
        let sim = borrow_state(state)?;
        if sim.player.class_index != DEATH_KNIGHT {
            return Ok(0);
        }
        let now = sim.clock_elapsed().as_secs_f64();
        sim.runes.slots[index].filter(|recharge| now < recharge.deadline())
    };
    let (start, duration) = recharge.map_or((0.0, 0.0), |r| (r.start, r.duration));
    state.push(Val::Num(start));
    state.push(Val::Num(duration));
    state.push(Val::Bool(recharge.is_none()));
    Ok(3)
}

pub(crate) fn spend_rune(state: &mut LuaState) -> LuaResult<u32> {
    let index =
        read_index(state)?.ok_or_else(|| runtime_error("SpendRune expects a slot in 1..6"))?;
    let base_duration = f64::from_stack(state, 2)?;
    if !base_duration.is_finite() || base_duration <= 0.0 {
        return Err(runtime_error(
            "SpendRune expects a finite positive base recharge",
        ));
    }
    expire_runes(state)?;
    {
        let mut sim = borrow_state_mut(state)?;
        if sim.player.class_index != DEATH_KNIGHT {
            return Err(runtime_error("SpendRune requires a Death Knight"));
        }
        let now = sim.clock_elapsed().as_secs_f64();
        // INFERRED (R88h142): haste scales the supplied recharge rate at spend time.
        let rate = 1.0 + sim.player.stats.haste_pct().max(0.0) / 100.0;
        sim.runes.schedule(index, now, base_duration / rate)?;
    }
    dispatch_update(state, index, false)?;
    Ok(0)
}

pub(crate) fn expire_runes(state: &mut LuaState) -> LuaResult<()> {
    let due = {
        let mut sim = borrow_state_mut(state)?;
        if sim.player.class_index != DEATH_KNIGHT {
            return Ok(());
        }
        let now = sim.clock_elapsed().as_secs_f64();
        sim.runes.clear_due(now)
    };
    for (index, ready) in due.into_iter().enumerate() {
        if ready {
            dispatch_update(state, index, true)?;
        }
    }
    Ok(())
}

/// The second value says on modern clients that the rune is ready, and on Mists that an effect
/// refreshed it: the stock frame plays `energize` for it. INFERRED: a normal recharge is no refresh.
fn dispatch_update(state: &mut LuaState, index: usize, ready: bool) -> LuaResult<()> {
    let ready = ready && cfg!(modern_retail_api);
    dispatch_event_now(
        state,
        "RUNE_POWER_UPDATE",
        &[Val::Num((index + 1) as f64), Val::Bool(ready)],
    )
}

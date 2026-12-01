//! INFERRED (R88h145): local completion of a supplied trainer talent wipe.

use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use rilua::{LuaResult, Val, vm::state::LuaState};

// Forever GlobalStrings: CONFIRM_TALENT_WIPE_1 asks to unlearn all talents.
const WIPE_ALL_TALENTS: f64 = 1.0;

pub(crate) struct Offer {
    cost: i64,
    config: i32,
}

pub(crate) fn stage_offer(state: &mut LuaState, args: &[Val]) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    sim.pending_talent_wipe = match args {
        [Val::Num(cost), Val::Num(kind), ..]
            if *kind == WIPE_ALL_TALENTS
                && *cost >= 0.0
                && *cost < i64::MAX as f64
                && cost.fract() == 0.0 =>
        {
            Some(Offer {
                cost: *cost as i64,
                config: sim.talents.active_config_id,
            })
        }
        _ => None,
    };
    Ok(())
}

pub(super) fn confirm_wipe(state: &mut LuaState) -> LuaResult<u32> {
    let config = charge_and_reset(&mut *borrow_state_mut(state)?);
    if let Some(config) = config {
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
        dispatch_event_now(state, "TRAIT_CONFIG_UPDATED", &[Val::Num(config.into())])?;
        dispatch_event_now(state, "PLAYER_TALENT_UPDATE", &[])?;
    }
    Ok(0)
}

fn charge_and_reset(sim: &mut SimState) -> Option<i32> {
    let offer = sim.pending_talent_wipe.take()?;
    if !sim.global_observations.talent_master_in_range || sim.player.money < offer.cost {
        return None;
    }
    if offer.config != sim.talents.active_config_id {
        return None;
    }
    sim.player.money -= offer.cost;
    sim.talents.wipe_active_loadout();
    Some(offer.config)
}

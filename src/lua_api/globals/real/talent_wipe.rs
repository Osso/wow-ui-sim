//! INFERRED (R88h145): local completion of a supplied trainer talent wipe.

use crate::lua_api::SimState;
use crate::lua_api::globals::real::admin_fields::boolean_arg;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::TableBuilder;
use rilua::{LuaResult, Val, vm::state::LuaState};

// GlobalStrings: CONFIRM_TALENT_WIPE_1 asks to unlearn all talents. The event of 3.3.5a has
// only the cost.
const WIPE_ALL_TALENTS: f64 = 1.0;

struct Offer {
    cost: i64,
    talent_set: u32,
}

#[derive(Default)]
pub(crate) struct TalentWipe {
    offer: Option<Offer>,
    trainer_in_range: bool,
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetTalentMasterInRange", set_trainer_in_range)
}

fn set_trainer_in_range(state: &mut LuaState) -> LuaResult<u32> {
    let in_range = boolean_arg(state, 1, "A_Admin.SetTalentMasterInRange")?;
    borrow_state_mut(state)?.talent_wipe.trainer_in_range = in_range;
    Ok(0)
}

/// `CheckTalentMasterDist()`.
pub(super) fn trainer_in_range(state: &mut LuaState) -> LuaResult<u32> {
    let in_range = borrow_state(state)?.talent_wipe.trainer_in_range;
    state.push(Val::Bool(in_range));
    Ok(1)
}

pub(crate) fn stage_offer(state: &mut LuaState, args: &[Val]) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let kind = args.get(1).unwrap_or(&Val::Num(WIPE_ALL_TALENTS));
    sim.talent_wipe.offer = match (args.first(), kind) {
        (Some(Val::Num(cost)), Val::Num(kind))
            if *kind == WIPE_ALL_TALENTS
                && *cost >= 0.0
                && *cost < i64::MAX as f64
                && cost.fract() == 0.0 =>
        {
            Some(Offer {
                cost: *cost as i64,
                talent_set: model::active_set(&sim),
            })
        }
        _ => None,
    };
    Ok(())
}

pub(super) fn confirm_wipe(state: &mut LuaState) -> LuaResult<u32> {
    let wiped = charge_and_reset(&mut *borrow_state_mut(state)?);
    if let Some(wiped) = wiped {
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
        model::publish(state, wiped)?;
    }
    Ok(0)
}

fn charge_and_reset(sim: &mut SimState) -> Option<u32> {
    let offer = sim.talent_wipe.offer.take()?;
    if !sim.talent_wipe.trainer_in_range || sim.player.money < offer.cost {
        return None;
    }
    if offer.talent_set != model::active_set(sim) {
        return None;
    }
    sim.player.money -= offer.cost;
    Some(model::wipe(sim))
}

/// The talent set is a trait configuration.
#[cfg(modern_retail_api)]
mod model {
    use super::*;

    pub(super) fn active_set(sim: &SimState) -> u32 {
        sim.talents.active_config_id as u32
    }

    /// Gives the reset configuration.
    pub(super) fn wipe(sim: &mut SimState) -> u32 {
        sim.talents.wipe_active_loadout();
        active_set(sim)
    }

    pub(super) fn publish(state: &mut LuaState, config: u32) -> LuaResult<()> {
        dispatch_event_now(state, "TRAIT_CONFIG_UPDATED", &[Val::Num(config.into())])?;
        dispatch_event_now(state, "PLAYER_TALENT_UPDATE", &[])
    }
}

/// Mists has one talent set, and only `PLAYER_TALENT_UPDATE` repaints the stock window.
#[cfg(feature = "client-mists")]
mod model {
    use super::*;

    pub(super) fn active_set(_sim: &SimState) -> u32 {
        1
    }

    /// Gives the reset set.
    pub(super) fn wipe(sim: &mut SimState) -> u32 {
        sim.mists_talents.unlearn_all();
        active_set(sim)
    }

    pub(super) fn publish(state: &mut LuaState, _set: u32) -> LuaResult<()> {
        crate::c_api::mists_talents::announce_change(state)?;
        Ok(())
    }
}

/// The talent set is a talent group of the class trees.
#[cfg(not(any(modern_retail_api, feature = "client-mists")))]
mod model {
    use super::*;
    use crate::c_api::classic_talents;
    use crate::lua_api::globals::real::legacy_talent_actions::publish_points_change;

    pub(super) fn active_set(sim: &SimState) -> u32 {
        classic_talents::active_group(sim)
    }

    /// Gives the number of points that are free again.
    pub(super) fn wipe(sim: &mut SimState) -> u32 {
        let group = active_set(sim);
        classic_talents::unlearn_all(sim, group)
    }

    pub(super) fn publish(state: &mut LuaState, points: u32) -> LuaResult<()> {
        publish_points_change(state, f64::from(points));
        Ok(())
    }
}

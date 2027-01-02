//! Incoming heals and absorbs of the units. See `docs/specs/heal-prediction.md`.

use crate::c_api::c_spell::{SpellTargeting, spell_targeting};
use crate::lua_api::SimState;
use crate::lua_api::game_data::spell_effect_amount;
use crate::lua_api::globals::unit_api::tokens_of_unit;
use crate::lua_api::globals::unit_misc::{party_index_for_guid, unit_token_for_guid};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use std::collections::HashMap;

/// A heal that is on its way to a unit.
#[derive(Clone, Debug, PartialEq)]
pub struct IncomingHeal {
    pub unit_guid: String,
    pub healer_guid: String,
    pub amount: f64,
}

#[derive(Clone, Debug, Default)]
pub struct HealPredictionState {
    /// Supplied heals of other units, one for each pair of unit and healer.
    pub supplied_heals: Vec<IncomingHeal>,
    /// By the GUID of the unit.
    pub damage_absorbs: HashMap<String, f64>,
    pub heal_absorbs: HashMap<String, f64>,
    /// The heal of the player that the last `UNIT_HEAL_PREDICTION` told about.
    announced: Option<IncomingHeal>,
}

/// The heal that the player casts now. INFERRED: its amount is the heal at the end of the cast.
fn own_heal(sim: &SimState) -> Option<IncomingHeal> {
    let cast = sim.casting.as_ref()?;
    let amount = spell_effect_amount(cast.spell_id);
    let helps = matches!(
        spell_targeting(sim, cast.spell_id),
        Some(SpellTargeting::Helpful)
    );
    if amount <= 0 || !helps {
        return None;
    }
    let friend = sim.current_target.as_ref().filter(|unit| !unit.is_enemy);
    let unit_guid = match (&cast.target, friend) {
        (Some(target), _) => target.guid.clone(),
        (None, Some(friend)) => friend.guid.clone(),
        (None, None) => sim.player.guid.clone(),
    };
    Some(IncomingHeal {
        unit_guid,
        healer_guid: sim.player.guid.clone(),
        amount: f64::from(amount),
    })
}

/// The heals on their way to the unit, from all healers or from one.
pub fn incoming_heals(sim: &SimState, unit_guid: &str, healer_guid: Option<&str>) -> f64 {
    let own = own_heal(sim);
    sim.heal_prediction
        .supplied_heals
        .iter()
        .chain(&own)
        .filter(|heal| heal.unit_guid == unit_guid)
        .filter(|heal| healer_guid.is_none_or(|healer| heal.healer_guid == healer))
        // A float `sum` of nothing is -0.
        .fold(0.0, |total, heal| total + heal.amount)
}

/// Sends `UNIT_HEAL_PREDICTION` when the heal that the player casts has changed.
pub fn announce_own_heal(state: &mut LuaState) -> LuaResult<()> {
    let (before, now) = {
        let mut sim = borrow_state_mut(state)?;
        let now = own_heal(&sim);
        let before = std::mem::replace(&mut sim.heal_prediction.announced, now.clone());
        (before, now)
    };
    if before == now {
        return Ok(());
    }
    let mut guids: Vec<String> = before
        .into_iter()
        .chain(now)
        .map(|heal| heal.unit_guid)
        .collect();
    guids.dedup();
    for guid in guids {
        fire_for_unit(state, "UNIT_HEAL_PREDICTION", &guid)?;
    }
    Ok(())
}

/// A member of the group that is also the target has the group token as its own.
fn group_token(sim: &SimState, guid: &str) -> Option<String> {
    let index = party_index_for_guid(sim, guid).filter(|_| sim.party_group_active)?;
    Some(format!("party{}", index + 1))
}

/// Sends the event for each token of the unit.
pub fn fire_for_unit(state: &mut LuaState, event: &str, guid: &str) -> LuaResult<()> {
    let tokens = {
        let sim = borrow_state(state)?;
        group_token(&sim, guid)
            .or_else(|| unit_token_for_guid(&sim, guid))
            .map(|unit| tokens_of_unit(&sim, &unit))
            .unwrap_or_default()
    };
    for token in tokens {
        let unit = create_string(state, &token);
        fire_named_event_state(state, event, &[unit]);
    }
    Ok(())
}

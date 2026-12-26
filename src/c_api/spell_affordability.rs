//! The power that a spell costs, compared with the power pools of the player.

use crate::client_profile::ACTIVE;
use crate::lua_api::SimState;
use crate::spell_power::{HEALTH_POWER_TYPE, SpellPowerCost, units_per_point};

const MANA_POWER_TYPE: i8 = 0;

/// The costs that apply to the player now.
pub(crate) fn applicable_costs(
    sim: &SimState,
    spell_id: u32,
) -> impl Iterator<Item = &'static SpellPowerCost> + '_ {
    crate::spell_power::get_spell_power(spell_id)
        .into_iter()
        .flatten()
        .filter(move |cost| cost_applies(sim, cost))
}

pub(crate) fn cost_applies(sim: &SimState, cost: &SpellPowerCost) -> bool {
    cost.required_aura_id == 0 || has_required_aura(sim, cost)
}

/// False for a cost that needs no aura.
pub(crate) fn has_required_aura(sim: &SimState, cost: &SpellPowerCost) -> bool {
    let mut buffs = sim.player.buffs.iter();
    buffs.any(|aura| aura.spell_id as u32 == cost.required_aura_id)
}

/// True when a pool holds less than the lowest price of a cost. A power type without a pool in the
/// simulator (Holy Power) is never short.
pub(crate) fn lacks_power(sim: &SimState, spell_id: u32) -> bool {
    applicable_costs(sim, spell_id).any(|cost| {
        power_pool(sim, cost.power_type)
            .is_some_and(|(current, _)| current < min_cost_points(sim, cost))
    })
}

/// The current and maximum power of a type, or nothing if the simulator holds no such pool.
pub(crate) fn power_pool(sim: &SimState, power_type: i8) -> Option<(i32, i32)> {
    let player = &sim.player;
    if power_type == HEALTH_POWER_TYPE {
        return Some((player.health, player.health_max));
    }
    let power_type = i32::from(power_type);
    if player.power_type == power_type {
        return Some((player.power, player.power_max));
    }
    player
        .secondary_powers
        .get(&power_type)
        .map(|pool| (pool.current, pool.max))
}

/// The lowest price of the spell in displayed points. VERIFIED on Retail, Mists and Forever (clean
/// room answer 147, item 4): each part is divided and cut to an integer before the sum. A power
/// that the spell gives is a negative amount in the table, and its price is 0 (VERIFIED, answer 321).
pub(crate) fn min_cost_points(sim: &SimState, cost: &SpellPowerCost) -> i32 {
    let price = cost.mana_cost / units_per_point(cost.power_type)
        + percentage(base_power(sim, cost.power_type), cost.cost_pct)
        + percentage(maximum_power(sim, cost.power_type), cost.cost_max_pct);
    price.max(0)
}

/// The price with the optional part. VERIFIED on Retail (answer 321, C4): not more than the maximum
/// power. INFERRED: without a pool in the simulator there is no limit.
pub(crate) fn total_cost_points(sim: &SimState, cost: &SpellPowerCost) -> i32 {
    let lowest = min_cost_points(sim, cost);
    let total = lowest + cost.optional_cost.max(0) / units_per_point(cost.power_type);
    match power_pool(sim, cost.power_type) {
        Some((_, maximum)) if ACTIVE.uses_retail_model() => total.min(maximum.max(lowest)),
        _ => total,
    }
}

/// The price of each second in whole displayed points (VERIFIED, answer 321, B3).
pub(crate) fn points_per_second(sim: &SimState, cost: &SpellPowerCost) -> i32 {
    let price = cost.cost_per_sec / units_per_point(cost.power_type)
        + percentage(base_power(sim, cost.power_type), cost.cost_per_sec_pct);
    price.max(0)
}

fn base_power(sim: &SimState, power_type: i8) -> i32 {
    if power_type == MANA_POWER_TYPE {
        base_mana(sim)
    } else {
        maximum_power(sim, power_type)
    }
}

/// The native client takes the percentage from the base mana (INFERRED, item 4). The simulator has
/// no base mana, so the maximum mana replaces it.
fn base_mana(sim: &SimState) -> i32 {
    maximum_power(sim, MANA_POWER_TYPE)
}

fn maximum_power(sim: &SimState, power_type: i8) -> i32 {
    power_pool(sim, power_type).map_or(0, |(_, maximum)| maximum)
}

fn percentage(maximum: i32, percent: f32) -> i32 {
    (maximum as f32 * percent / 100.0) as i32
}

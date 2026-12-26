//! The power that a spell costs, compared with the power pools of the player.

use crate::client_profile::ACTIVE;
use crate::lua_api::SimState;
use crate::spell_power::{HEALTH_POWER_TYPE, MANA_POWER_TYPE, SpellPowerCost, units_per_point};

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
/// room answers 147 and 323): each part is a whole number before the sum. The part of the base mana
/// is rounded, and so is the part of the maximum power (VERIFIED for health on Retail, answer 325;
/// INFERRED for the others). The flat amount is cut. A power that the spell gives is a negative amount
/// in the table, and its price is 0 (VERIFIED, answer 321).
pub(crate) fn min_cost_points(sim: &SimState, cost: &SpellPowerCost) -> i32 {
    let price = cost.mana_cost / units_per_point(cost.power_type)
        + base_part(sim, cost.power_type, cost.cost_pct)
        + percent_part(cost.cost_max_pct, maximum_power(sim, cost.power_type));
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
        + base_part(sim, cost.power_type, cost.cost_per_sec_pct);
    price.max(0)
}

/// VERIFIED on Retail, Mists and Forever (clean room answer 323, E1): 32 bits in this order, rounded
/// to the nearest whole number. INFERRED: an exact .5 to the even one, and the same rule for the
/// price of each second.
fn base_part(sim: &SimState, power_type: i8, percent: f32) -> i32 {
    percent_part(percent, base_power(sim, power_type))
}

fn percent_part(percent: f32, power: i32) -> i32 {
    (percent * power as f32 * 0.01).round_ties_even() as i32
}

/// INFERRED: the maximum, for a power that is not mana and on a client without a known base mana.
fn base_power(sim: &SimState, power_type: i8) -> i32 {
    let base_mana = (power_type == MANA_POWER_TYPE)
        .then(|| crate::base_mana::player_base_mana(sim))
        .flatten();
    base_mana.unwrap_or_else(|| maximum_power(sim, power_type))
}

fn maximum_power(sim: &SimState, power_type: i8) -> i32 {
    power_pool(sim, power_type).map_or(0, |(_, maximum)| maximum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_part_of_the_base_mana_is_rounded() {
        let mut sim = SimState::default();
        for (base, percent, want) in [
            (250_000, 2.0, 5000),
            (412, 7.0, 29),    // 28.84
            (1760, 37.8, 665), // 665.28
            (0, 10.0, 0),
        ] {
            sim.player.supplied_base_mana = Some(base);
            assert_eq!(base_part(&sim, MANA_POWER_TYPE, percent), want);
        }
    }
}

//! The power that a spell costs, compared with the power pools of the player.

use crate::lua_api::SimState;
use crate::spell_power::SpellPowerCost;

/// The power pool that pays with health.
const HEALTH_POWER_TYPE: i32 = -2;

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

fn cost_applies(sim: &SimState, cost: &SpellPowerCost) -> bool {
    cost.required_aura_id == 0
        || sim
            .player
            .buffs
            .iter()
            .any(|aura| aura.spell_id as u32 == cost.required_aura_id)
}

/// The current and maximum power of a type, or nothing if the simulator holds no such pool.
pub(crate) fn power_pool(sim: &SimState, power_type: i8) -> Option<(i32, i32)> {
    let power_type = i32::from(power_type);
    let player = &sim.player;
    if power_type == HEALTH_POWER_TYPE {
        return Some((player.health, player.health_max));
    }
    if player.power_type == power_type {
        return Some((player.power, player.power_max));
    }
    player
        .secondary_powers
        .get(&power_type)
        .map(|pool| (pool.current, pool.max))
}

/// The pool is in displayed points, the cost in the units of the table (15 rage is 150).
pub(crate) fn can_pay((current, maximum): (i32, i32), cost: &SpellPowerCost) -> bool {
    let units = crate::spell_power::units_per_point(cost.power_type);
    current * units >= spell_power_min_cost((maximum * units) as f32, cost)
}

/// INFERRED: the units of the table, and a percentage of the maximum power (clean room request
/// 147, item 4).
pub(crate) fn spell_power_min_cost(player_power_max: f32, cost: &SpellPowerCost) -> i32 {
    if cost.mana_cost > 0 {
        return cost.mana_cost;
    }
    if cost.cost_pct > 0.0 {
        return (player_power_max * (cost.cost_pct / 100.0)).round() as i32;
    }
    0
}

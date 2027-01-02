//! The power that a spell costs, compared with the power pools of the player.

use crate::client_profile::ACTIVE;
use crate::lua_api::SimState;
use crate::spell_description_resolver::has_aura;
use crate::spell_power::{
    HEALTH_POWER_TYPE, MANA_POWER_TYPE, SpellPowerCost, base_maximum, units_per_point,
};

const COMBO_POINTS_POWER_TYPE: i8 = 4;

/// The costs that apply to the player now.
pub fn applicable_costs(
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

/// False for a cost that needs no aura. The aura can be a hidden passive spell of the specialization.
pub(crate) fn has_required_aura(sim: &SimState, cost: &SpellPowerCost) -> bool {
    has_aura(sim, cost.required_aura_id)
}

/// True when a pool holds less than the lowest price of a cost. A power type without a pool in the
/// simulator (Holy Power) is never short.
pub(crate) fn lacks_power(sim: &SimState, spell_id: u32) -> bool {
    applicable_costs(sim, spell_id).any(|cost| {
        power_pool(sim, cost.power_type)
            .is_some_and(|(current, _)| current < min_cost_points(sim, cost))
    })
}

/// With game rule 112, a spell that costs combo points needs the unit that holds them as the target
/// (VERIFIED on Forever, clean room answer 707). Known gap: an aura that lifts this rule.
pub(crate) fn lacks_combo_target(sim: &SimState, spell_id: u32) -> bool {
    sim.game_rules.has_single_target_combo_points()
        && applicable_costs(sim, spell_id).any(|cost| cost.power_type == COMBO_POINTS_POWER_TYPE)
        && !targets_combo_holder(sim)
}

fn targets_combo_holder(sim: &SimState) -> bool {
    let target = sim.current_target.as_ref().map(|unit| &unit.guid);
    let has_points =
        power_pool(sim, COMBO_POINTS_POWER_TYPE).is_some_and(|(current, _)| current != 0);
    has_points && target.is_some() && target == sim.player.combo_points_target_guid.as_ref()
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
/// room answers 147, 323 and 326): each part is a whole number before the sum. The part of the base
/// mana and the part of the maximum power are rounded, and the flat amount is cut. A power that the
/// spell gives is a negative amount in the table, and its price is 0 (VERIFIED, answer 321).
pub(crate) fn min_cost_points(sim: &SimState, cost: &SpellPowerCost) -> i32 {
    let price = cost.mana_cost / units_per_point(cost.power_type)
        + base_part(sim, cost.power_type, cost.cost_pct)
        + maximum_part(sim, cost);
    #[cfg(feature = "client-mists")]
    let price = low_level_price(cost.spell_id, sim.player.level, price);
    price.max(0)
}

/// The number of `$c` in a spell text. VERIFIED on Retail, PTR, Forever and Mists (clean room answer 496, Q3): the
/// first cost of the spell, also if another cost has the active power of the player, in the units of the table.
/// A percentage is the mana that it gives. INFERRED on the other clients, where no text has `$c`.
pub(crate) fn table_cost(sim: &SimState, spell_id: u32) -> Option<i32> {
    let cost = crate::spell_power::get_spell_power(spell_id)?.first()?;
    let parts = base_part(sim, cost.power_type, cost.cost_pct) + maximum_part(sim, cost);
    Some(cost.mana_cost + parts * units_per_point(cost.power_type))
}

/// VERIFIED on Mists (clean room answer 323, E1): the whole price has the factor of the cast time, and
/// is rounded to the nearest whole number again. INFERRED (A4): a half goes to the even number.
#[cfg(feature = "client-mists")]
fn low_level_price(spell_id: u32, level: i32, price: i32) -> i32 {
    let factor = crate::spell_amounts::cast_time_factor(spell_id, level);
    (price as f32 * factor).round_ties_even() as i32
}

/// VERIFIED on Retail and Forever (answer 326, B): nothing for a cost that also has a part of the base
/// mana. INFERRED on the other clients.
fn maximum_part(sim: &SimState, cost: &SpellPowerCost) -> i32 {
    if cost.cost_pct != 0.0 {
        return 0;
    }
    percent_part(cost.cost_max_pct, cost_maximum(sim, cost.power_type))
}

/// VERIFIED on Retail and Forever (answer 326, B): health and mana have the maximum of the player,
/// "most other powers" that of the table. INFERRED: all other powers, and PTR. The other clients use
/// the maximum of the player (VERIFIED on Mists).
fn cost_maximum(sim: &SimState, power_type: i8) -> i32 {
    if let Some(maximum) = bar_maximum(sim, power_type) {
        return maximum;
    }
    let is_of_player = matches!(power_type, HEALTH_POWER_TYPE | MANA_POWER_TYPE);
    if is_of_player || !ACTIVE.shares_retail_12_api() {
        maximum_power(sim, power_type)
    } else {
        base_maximum(power_type)
    }
}

/// The price with the optional part. VERIFIED on Retail (answer 321, C4): not more than the maximum
/// power. INFERRED: without a pool in the simulator there is no limit.
pub fn total_cost_points(sim: &SimState, cost: &SpellPowerCost) -> i32 {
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

/// INFERRED: the maximum, for a power that is not mana.
fn base_power(sim: &SimState, power_type: i8) -> i32 {
    if let Some(maximum) = bar_maximum(sim, power_type) {
        return maximum;
    }
    if power_type == MANA_POWER_TYPE {
        return crate::base_mana::player_base_mana(sim);
    }
    maximum_power(sim, power_type)
}

/// The maximum of a power that a `UnitPowerBar` of the player gives, for both percentages: 0 without a
/// bar. VERIFIED on Retail, PTR and Forever (clean room answer 329, C). The simulator has a bar for type
/// 10 only. `None`: a power without a bar. INFERRED for Mists, Era and Anniversary.
#[cfg(community_api)]
fn bar_maximum(sim: &SimState, power_type: i8) -> Option<i32> {
    const ALTERNATE: i8 = 10;
    match power_type {
        ALTERNATE => Some(sim.unit_power_bars.player_maximum()),
        23..=25 => Some(0),
        _ => None,
    }
}

/// 3.3.5a has no state of a `UnitPowerBar`.
#[cfg(not(community_api))]
fn bar_maximum(_: &SimState, _: i8) -> Option<i32> {
    None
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

    /// Blink costs 35 percent on Era and Anniversary, Holy Light (Rank 1) 29 percent on Wrath.
    #[cfg(any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wrath"
    ))]
    #[test]
    fn a_percentage_is_of_the_base_mana_of_the_class_and_the_level() {
        let (spell_id, class_index, prices): (u32, i32, &[(i32, i32)]) =
            if cfg!(feature = "client-wrath") {
                (635, 2, &[(60, 438), (61, 480), (70, 856), (80, 1274)])
            } else {
                (1953, 8, &[(60, 425)])
            };
        let cost = crate::spell_power::get_spell_power(spell_id).unwrap()[0];
        let mut sim = SimState::default();
        let mut price_at = |class_index, level| {
            sim.player.class_index = class_index;
            sim.player.level = level;
            min_cost_points(&sim, &cost)
        };
        for &(level, price) in prices {
            assert_eq!(price_at(class_index, level), price, "level {level}");
            assert_eq!(price_at(1, level), 0, "a warrior at level {level}");
        }
    }

    #[test]
    fn a_part_of_the_maximum_needs_a_cost_without_a_part_of_the_base() {
        let mut sim = SimState::default();
        sim.player.power_type = 3;
        sim.player.power_max = 150;
        let mut cost = crate::spell_power::get_spell_power(3).unwrap()[0];
        cost.mana_cost = 0;
        cost.cost_max_pct = 30.0;
        // The mana pool of the test is not the active power.
        let mana = crate::lua_api::state::SecondaryPowerState {
            current: 999,
            max: 999,
        };
        sim.player.secondary_powers.insert(0, mana);
        assert_eq!(min_cost_points(&sim, &cost), 300, "299.7 mana");
        cost.power_type = 3;
        let energy = if ACTIVE.shares_retail_12_api() {
            30
        } else {
            45
        };
        assert_eq!(min_cost_points(&sim, &cost), energy);
        cost.cost_pct = 0.001;
        assert_eq!(min_cost_points(&sim, &cost), 0);
    }

    /// Fireball (133) has the full cast time from level 20.
    #[cfg(feature = "client-mists")]
    #[test]
    fn a_spell_with_a_shorter_cast_time_costs_less() {
        let mut sim = SimState::default();
        sim.player.supplied_base_mana = Some(100_000);
        let cost = crate::spell_power::get_spell_power(133).unwrap()[0];
        let mut price_at = |level| {
            sim.player.level = level;
            min_cost_points(&sim, &cost)
        };
        let full = price_at(20);
        assert!(full > 0);
        assert_eq!(price_at(90), full);
        let expected = full as f32 * (1855.0 / 2250.0);
        assert_eq!(price_at(10), expected.round_ties_even() as i32);
    }

    /// Heart Strike costs 10 percent of the maximum health with one aura, 3 percent with another.
    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    #[test]
    fn a_health_cost_is_a_percentage_of_the_maximum_health() {
        let mut sim = SimState::default();
        sim.player.health_max = 1000;
        let costs = crate::spell_power::get_spell_power(206930).unwrap();
        let health = costs
            .iter()
            .filter(|cost| cost.power_type == HEALTH_POWER_TYPE);
        let points: Vec<_> = health.map(|cost| min_cost_points(&sim, cost)).collect();
        assert_eq!(points, [100, 30]);
    }
}

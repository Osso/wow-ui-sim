//! Power costs of spells from the tables of each client (`tools/gen_spell_recovery.py`).
//! Anniversary uses the table of Era. See `docs/specs/spell-recovery.md`.

use crate::client_profile::{ACTIVE, ClientProfile};

/// A row of `SpellPower`. The amounts are in the units of the table (`units_per_point`).
#[derive(Debug, Clone, Copy)]
pub struct SpellPowerCost {
    spell_id: u32,
    pub power_type: i8,
    pub mana_cost: i32,
    /// A percentage of the base mana.
    pub cost_pct: f32,
    /// A percentage of the maximum power.
    pub cost_max_pct: f32,
    pub cost_per_sec: f32,
    pub required_aura_id: u32,
    pub optional_cost: i32,
}

/// A row of the generated tables: (`PowerCostPct`, `PowerCostMaxPct`) is the fourth value.
const fn cost(
    spell_id: u32,
    power_type: i8,
    mana_cost: i32,
    (cost_pct, cost_max_pct): (f32, f32),
    cost_per_sec: f32,
    required_aura_id: u32,
    optional_cost: i32,
) -> SpellPowerCost {
    SpellPowerCost {
        spell_id,
        power_type,
        mana_cost,
        cost_pct,
        cost_max_pct,
        cost_per_sec,
        required_aura_id,
        optional_cost,
    }
}

/// Sorted by spell ID, then by the order of the costs.
#[cfg(feature = "client-retail")]
static COSTS: &[SpellPowerCost] = include!("../data/spell_power/retail.rs");
#[cfg(feature = "client-ptr")]
static COSTS: &[SpellPowerCost] = include!("../data/spell_power/ptr.rs");
#[cfg(feature = "client-wowforever")]
static COSTS: &[SpellPowerCost] = include!("../data/spell_power/wowforever.rs");
#[cfg(feature = "client-wrath")]
static COSTS: &[SpellPowerCost] = include!("../data/spell_power/wrath.rs");
#[cfg(feature = "client-mists")]
static COSTS: &[SpellPowerCost] = include!("../data/spell_power/mists.rs");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static COSTS: &[SpellPowerCost] = include!("../data/spell_power/era.rs");

pub fn get_spell_power(spell_id: u32) -> Option<&'static [SpellPowerCost]> {
    let start = COSTS.partition_point(|cost| cost.spell_id < spell_id);
    let rows = &COSTS[start..];
    let costs = &rows[..rows.partition_point(|cost| cost.spell_id == spell_id)];
    (!costs.is_empty()).then_some(costs)
}

/// The table units of one displayed point: VERIFIED, `PowerType.DisplayModifier` of each client.
/// 15 rage is 150 in the table.
pub fn units_per_point(power_type: i8) -> i32 {
    match (power_type, ACTIVE) {
        (4, ClientProfile::Wrath) => 1000, // Happiness; combo points on the other clients.
        (7, ClientProfile::Mists) | (13, _) => 100,
        (14, ClientProfile::Mists) | (1 | 6 | 7 | 8 | 18, _) => 10,
        _ => 1,
    }
}

pub fn power_type_name(power_type: i8) -> &'static str {
    match power_type {
        -2 => "HEALTH",
        0 => "MANA",
        1 => "RAGE",
        2 => "FOCUS",
        3 => "ENERGY",
        4 => "COMBO_POINTS",
        5 => "RUNES",
        6 => "RUNIC_POWER",
        7 => "SOUL_SHARDS",
        8 => "LUNAR_POWER",
        9 => "HOLY_POWER",
        10 => "ALTERNATE_POWER",
        11 => "MAELSTROM",
        12 => "CHI",
        13 => "INSANITY",
        17 => "FURY",
        19 => "ESSENCE",
        _ => "MANA",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_costs_of_a_spell_are_those_of_the_client() {
        assert!(COSTS.is_sorted_by_key(|cost| cost.spell_id));
        let first = get_spell_power(19750).expect("Flash of Light has a cost")[0];
        let expected = match ACTIVE {
            ClientProfile::Retail | ClientProfile::Ptr => (0, 10.0),
            ClientProfile::Wrath => (0, 7.0),
            ClientProfile::Mists => (0, 37.8),
            ClientProfile::Era | ClientProfile::Anniversary | ClientProfile::WowForever => {
                (35, 0.0)
            }
        };
        assert_eq!((first.mana_cost, first.cost_pct), expected);
        assert!(get_spell_power(999_999_999).is_none());
    }
}

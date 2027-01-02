pub use sim_base::spell_power::HEALTH_POWER_TYPE;
pub use sim_base::spell_power::MANA_POWER_TYPE;
pub use sim_base::spell_power::base_maximum;
use sim_base::spell_power::find_power_type;
pub use sim_base::spell_power::power_type_token;
/// The name of a cost in a tooltip.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CostName {
    PowerType,
    /// The global string of a `PowerDisplay` row.
    Display(&'static str),
    /// The cost text of a `UnitPowerBar` row. The client puts the amount before it.
    Bar(&'static str),
}

/// A row of `SpellPower`. The amounts are in the units of the table (`units_per_point`).
#[derive(Debug, Clone, Copy)]
pub struct SpellPowerCost {
    pub spell_id: u32,
    pub power_type: i8,
    pub mana_cost: i32,
    /// A percentage of the base mana.
    pub cost_pct: f32,
    /// A percentage of the maximum power.
    pub cost_max_pct: f32,
    pub cost_per_sec: i32,
    /// A percentage of the base mana.
    pub cost_per_sec_pct: f32,
    pub required_aura_id: u32,
    pub optional_cost: i32,
    pub name: CostName,
}

impl SpellPowerCost {
    pub const fn with_display(mut self, global_string: &'static str) -> Self {
        self.name = CostName::Display(global_string);
        self
    }

    pub const fn with_bar(mut self, cost_text: &'static str) -> Self {
        self.name = CostName::Bar(cost_text);
        self
    }
}

/// A row of the generated tables. The pairs are (`PowerCostPct`, `PowerCostMaxPct`) and
/// (`ManaPerSecond`, `PowerPctPerSecond`).
const fn cost(
    spell_id: u32,
    power_type: i8,
    mana_cost: i32,
    (cost_pct, cost_max_pct): (f32, f32),
    (cost_per_sec, cost_per_sec_pct): (i32, f32),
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
        cost_per_sec_pct,
        required_aura_id,
        optional_cost,
        name: CostName::PowerType,
    }
}

/// Sorted by spell ID, then by the order of the costs.
#[cfg(feature = "client-retail")]
static COSTS: &[SpellPowerCost] = include!("../../../data/blizzard/spell_power/retail.rs");
#[cfg(feature = "client-ptr")]
static COSTS: &[SpellPowerCost] = include!("../../../data/blizzard/spell_power/ptr.rs");
#[cfg(feature = "client-wowforever")]
static COSTS: &[SpellPowerCost] = include!("../../../data/blizzard/spell_power/wowforever.rs");
#[cfg(feature = "client-wrath")]
static COSTS: &[SpellPowerCost] = include!("../../../data/blizzard/spell_power/wrath.rs");
#[cfg(feature = "client-mists")]
static COSTS: &[SpellPowerCost] = include!("../../../data/blizzard/spell_power/mists.rs");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static COSTS: &[SpellPowerCost] = include!("../../../data/blizzard/spell_power/era.rs");

pub fn get_spell_power(spell_id: u32) -> Option<&'static [SpellPowerCost]> {
    let start = COSTS.partition_point(|cost| cost.spell_id < spell_id);
    let rows = &COSTS[start..];
    let costs = &rows[..rows.partition_point(|cost| cost.spell_id == spell_id)];
    (!costs.is_empty()).then_some(costs)
}

/// The table units of one displayed point: VERIFIED, `PowerType.DisplayModifier` of each client.
/// 15 rage is 150 in the table.
pub fn units_per_point(power_type: i8) -> i32 {
    find_power_type(power_type).map_or(1, |row| row.units_per_point)
}

/// `MANA_COST`: the global string of a cost, from the table and not from the token (clean room
/// answer 321, A1).
pub fn power_cost_string(power_type: i8) -> Option<&'static str> {
    if power_type == HEALTH_POWER_TYPE {
        return Some("HEALTH_COST");
    }
    find_power_type(power_type).map(|row| row.cost_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client_profile::{ACTIVE, ClientProfile};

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

    #[test]
    fn each_cost_has_a_text() {
        // The alternate powers and one old Retail spell of type 15 have no global string.
        // The stock GlobalStrings.lua of Wrath has no HAPPINESS_POINTS.
        let is_stock_text =
            |cost: &SpellPowerCost| ACTIVE == ClientProfile::Wrath && cost.power_type == 4;
        let can_miss_a_text =
            |cost: &SpellPowerCost| matches!(cost.power_type, 10 | 15 | 25) || is_stock_text(cost);
        let has_own_name = |cost: &SpellPowerCost| cost.name != CostName::PowerType;
        for cost in COSTS {
            let name = power_cost_string(cost.power_type);
            let text = name.and_then(crate::global_strings::get_global_string);
            assert!(
                text.is_some() || has_own_name(cost) || can_miss_a_text(cost),
                "{cost:?}"
            );
        }
    }

    /// The token of type 5 is `RUNES`.
    #[cfg(modern_retail_api)]
    #[test]
    fn the_cost_string_is_not_built_from_the_token() {
        let (type_id, token, cost_string) = if ACTIVE.uses_retail_model() {
            (5, "RUNES", "RUNE_COST")
        } else {
            (27, "HAPPINESS", "HAPPINESS_POINTS")
        };
        assert_eq!(power_type_token(type_id), Some(token));
        assert_eq!(power_cost_string(type_id), Some(cost_string));
    }
}

//! Resource-cost payload shared by C_TooltipInfo spell producers.
//! R81 Q2: opaque resource helpers remain host-supplied final display text.

use crate::c_api::spell_affordability::{
    applicable_costs, min_cost_points, points_per_second, total_cost_points,
};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::global_strings::get_global_string;
use crate::lua_api::SimState;
use crate::spell_description_resolver::amount_text::{filled, plain_integer_text};
use crate::spell_power::{CostName, HEALTH_POWER_TYPE, SpellPowerCost, power_cost_string};
use crate::spell_ranges::{SpellRangeRule, spell_range};

/// Explicit host context for testing/feeding the native outer cost gates.
/// Native normal getters use mode 0 with content suppression clear (WM98).
#[derive(Clone, Copy, Debug, Default)]
pub struct SpellTooltipCostContext {
    pub mode: i32,
    pub suppress_content: bool,
    pub attributes_9: Option<u32>,
}

/// The cost text that a host supplies. An empty text hides the cost.
pub(crate) fn spell_cost_line(sim: &SimState, spell_id: u32) -> Option<&str> {
    let text = supplied_cost(sim, spell_id).filter(|text| !text.is_empty())?;
    shows_cost(sim, spell_id).then_some(text)
}

/// A cost from the client table as a text.
#[derive(Debug, PartialEq)]
pub(crate) enum CostText {
    /// A global string and the values of its `%s`.
    Global {
        name: String,
        values: Vec<String>,
    },
    Plain(String),
}

impl CostText {
    pub(crate) fn global(name: &str, values: Vec<String>) -> Self {
        CostText::Global {
            name: name.to_owned(),
            values,
        }
    }
}

/// The costs that the tooltip shows, in the order of the table (clean room answer 321). None if a
/// host supplies the text.
pub(crate) fn table_cost_texts(sim: &SimState, spell_id: u32) -> Vec<CostText> {
    if supplied_cost(sim, spell_id).is_some() || !shows_cost(sim, spell_id) {
        return Vec::new();
    }
    applicable_costs(sim, spell_id)
        .filter(|cost| !class_hides_cost(sim, cost))
        .filter_map(|cost| cost_text(sim, cost))
        .collect()
}

/// VERIFIED on Forever (answer 325, D): no combo points for a class whose `ChrClasses` row has the
/// flag 8388608. Field read directly: `ChrClasses.Flags` of build 1.60.1.70707 (wago.tools/db2) is
/// 8425472 for Warrior (1) and 8392704 for Mage (8); no other class has the flag. Its name is UNKNOWN.
fn class_hides_cost(sim: &SimState, cost: &SpellPowerCost) -> bool {
    const COMBO_POINTS: i8 = 4;
    const CLASSES_WITHOUT_COMBO_POINTS: [i32; 2] = [1, 8];
    ACTIVE == ClientProfile::WowForever
        && cost.power_type == COMBO_POINTS
        && CLASSES_WITHOUT_COMBO_POINTS.contains(&sim.player.class_index)
}

pub(crate) fn cost_text(sim: &SimState, cost: &SpellPowerCost) -> Option<CostText> {
    let total = total_cost_points(sim, cost);
    let per_second = points_per_second(sim, cost);
    if total == 0 && per_second == 0 {
        return None;
    }
    if shows_health_percentage(cost) {
        let percent = health_percentage(sim, cost, total)?;
        return Some(CostText::global("HEALTH_COST_PCT", vec![percent]));
    }
    let amount = total_text(sim, min_cost_points(sim, cost), total);
    let per_second = (per_second > 0).then(|| plain_integer_text(sim, per_second));
    match cost.name {
        CostName::Bar(text) => Some(CostText::Plain(bar_cost_text(text, &amount))),
        CostName::Display(name) => display_cost_text(name, amount, per_second),
        CostName::PowerType => {
            let string = power_cost_string(cost.power_type)?;
            type_cost_text(string, (total > 0).then_some(amount), per_second)
        }
    }
}

/// `8 Willpower`: VERIFIED on Retail, PTR, Forever and Mists (answer 325, A). The `%d` of the Mists text
/// `%d Chi` gets no value from the client, so its number is UNKNOWN and left out here.
fn bar_cost_text(text: &str, amount: &str) -> String {
    let name = text.trim_start_matches("%d ");
    format!("{amount} {name}")
}

/// VERIFIED on Retail, PTR and Forever (answer 325, C): 32 bits in this order, so 15 percent is not
/// exactly whole and gives `15.0`. Mists has the rounded number of the table.
/// INFERRED: no text without a maximum health, which has no percentage.
fn health_percentage(sim: &SimState, cost: &SpellPowerCost, total: i32) -> Option<String> {
    let maximum = sim.player.health_max;
    if maximum <= 0 {
        return None;
    }
    if !ACTIVE.shares_retail_12_api() {
        return Some(plain_integer_text(sim, cost.cost_max_pct.round() as i32));
    }
    let percent = total as f32 / maximum as f32 * 100.0;
    let decimals = usize::from(percent.fract() > 0.0);
    Some(format!("{percent:.decimals$}"))
}

/// `25`, or `1 to 5` with an optional part.
fn total_text(sim: &SimState, lowest: i32, total: i32) -> String {
    let total_text = plain_integer_text(sim, total);
    if total == lowest {
        return total_text;
    }
    let lowest = plain_integer_text(sim, lowest);
    filled("INT_SPELL_POINTS_SPREAD_TEMPLATE", &[&lowest, &total_text])
}

/// VERIFIED on Retail, PTR, Forever (answer 325, C) and Mists (answer 321, A4).
fn shows_health_percentage(cost: &SpellPowerCost) -> bool {
    let has_other_parts =
        cost.optional_cost != 0 || cost.cost_per_sec != 0 || cost.cost_per_sec_pct != 0.0;
    cost.power_type == HEALTH_POWER_TYPE
        && cost.cost_max_pct != 0.0
        && cost.cost_pct == 0.0
        && !(ACTIVE.shares_retail_12_api() && has_other_parts)
}

/// VERIFIED (answer 325, B): a cost with a `PowerDisplay` row shows its base amount also if that is 0.
fn display_cost_text(name: &str, amount: String, per_second: Option<String>) -> Option<CostText> {
    let name = get_global_string(name)?.to_owned();
    Some(match per_second {
        None => CostText::global("POWER_DISPLAY_COST", vec![amount, name]),
        Some(per_second) => CostText::global(
            "POWER_DISPLAY_COST_PER_TIME",
            vec![amount, name, per_second],
        ),
    })
}

/// `MANA_COST`, `MANA_COST_PER_TIME` or `MANA_COST_PER_TIME_NO_BASE`. No text if the client does not
/// have the string.
fn type_cost_text(
    string: &str,
    total: Option<String>,
    per_second: Option<String>,
) -> Option<CostText> {
    let suffix = match (&total, &per_second) {
        (_, None) => "",
        (Some(_), Some(_)) => "_PER_TIME",
        (None, Some(_)) => "_PER_TIME_NO_BASE",
    };
    let name = format!("{string}{suffix}");
    get_global_string(&name)?;
    let values = total.into_iter().chain(per_second).collect();
    Some(CostText::Global { name, values })
}

fn supplied_cost(sim: &SimState, spell_id: u32) -> Option<&str> {
    sim.spell_tooltip_inputs.get(&spell_id)?.cost.as_deref()
}

/// WM98: isLink and dontOverride are not cost-exclusion conditions.
fn shows_cost(sim: &SimState, spell_id: u32) -> bool {
    let context = sim
        .spell_tooltip_cost_contexts
        .get(&spell_id)
        .copied()
        .unwrap_or_default();
    let hides_cost = context.attributes_9.map_or_else(
        || spell_range(spell_id).has(SpellRangeRule::HidesCost),
        |attributes| attributes & 32768 != 0,
    );
    let input_mode = sim
        .spell_tooltip_inputs
        .get(&spell_id)
        .map(|input| input.mode);
    context.mode != 1 && input_mode != Some(1) && !context.suppress_content && !hides_cost
}

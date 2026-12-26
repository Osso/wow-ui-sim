//! Resource-cost payload shared by C_TooltipInfo spell producers.
//! R81 Q2: opaque resource helpers remain host-supplied final display text.

use crate::c_api::spell_affordability::{applicable_costs, total_cost_points};
use crate::client_profile::ACTIVE;
use crate::lua_api::SimState;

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

/// The cost from the client table: a global string with one `%s`, and the amount of
/// `C_Spell.GetSpellPowerCost`. Only a spell with exactly one cost that applies, without a
/// part per second and without an optional part. The other texts are UNKNOWN.
pub(crate) fn plain_cost(sim: &SimState, spell_id: u32) -> Option<(&'static str, i32)> {
    if supplied_cost(sim, spell_id).is_some() || !shows_cost(sim, spell_id) {
        return None;
    }
    let mut costs = applicable_costs(sim, spell_id);
    let cost = costs.next()?;
    if costs.next().is_some() || cost.cost_per_sec != 0.0 || cost.optional_cost != 0 {
        return None;
    }
    let amount = total_cost_points(sim, cost);
    let text = plain_cost_string(cost.power_type)?;
    (amount > 0).then_some((text, amount))
}

/// The power types from 8 have another meaning on the older clients.
fn plain_cost_string(power_type: i8) -> Option<&'static str> {
    let is_mainline = !ACTIVE.has_legacy_item_globals();
    Some(match power_type {
        -2 => "HEALTH_COST",
        0 => "MANA_COST",
        1 => "RAGE_COST",
        2 => "FOCUS_COST",
        3 => "ENERGY_COST",
        6 => "RUNIC_POWER_COST",
        9 => "HOLY_POWER_COST",
        12 => "CHI_COST",
        8 if is_mainline => "LUNAR_POWER_COST",
        11 if is_mainline => "MAELSTROM_COST",
        13 if is_mainline => "INSANITY_COST",
        17 if is_mainline => "FURY_COST",
        19 if is_mainline => "ESSENCE_COST",
        _ => return None,
    })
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
    let attributes = context
        .attributes_9
        .or_else(|| crate::spells::get_spell(spell_id).and_then(|spell| spell.attributes_9))
        .unwrap_or_else(unknown_spell_attributes_9);
    let input_mode = sim
        .spell_tooltip_inputs
        .get(&spell_id)
        .map(|input| input.mode);
    context.mode != 1
        && input_mode != Some(1)
        && !context.suppress_content
        && attributes & 32768 == 0
}

/// UNKNOWN: no attribute row. Treat absent bits as clear, without claiming
/// native missing-data behavior. All profiles share this single named seam.
fn unknown_spell_attributes_9() -> u32 {
    0
}

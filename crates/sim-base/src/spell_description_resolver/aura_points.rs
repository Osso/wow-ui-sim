//! `AuraData.points`: the amounts of an aura that the server sends (clean room answer 713, A).

use super::Reader;
use crate::client_profile::ACTIVE;
use crate::lua_api::game_data::AuraInfo;
use crate::lua_api::state::SimState;
use crate::spell_amounts::{AmountKey, is_direct};

/// VERIFIED on Retail and Forever: the client keeps the order and each 0 of the server.
/// The supplied amounts, or those that the simulator calculates.
pub(crate) fn aura_points(sim: &SimState, aura: &AuraInfo, source_unit: &str) -> Vec<i32> {
    let input = sim.aura_tooltip_inputs.get(&aura.aura_instance_id);
    let points = match input.and_then(|input| input.points.as_ref()) {
        Some(points) => points.clone(),
        None => calculated_points(sim, aura.spell_id as u32, source_unit),
    };
    points.into_iter().map(whole).collect()
}

/// One amount for each effect of the spell. INFERRED: 0 for an effect without an amount, or that applies no aura.
/// Empty when the simulator knows no amount of the spell.
fn calculated_points(sim: &SimState, spell_id: u32, source_unit: &str) -> Vec<f64> {
    let reader = Reader {
        has_modifiers: source_unit == "player" && !ACTIVE.is_classic(),
        ..Reader::new(sim)
    };
    let count = crate::spell_lookup::effect_count(spell_id).unwrap_or(0);
    let amounts: Vec<_> = (1..=count)
        .map(|index| {
            let key = AmountKey::Effect(spell_id, index);
            (!is_direct(key)).then(|| reader.sent_amount(spell_id, index))?
        })
        .collect();
    if amounts.iter().all(Option::is_none) {
        return Vec::new();
    }
    amounts.into_iter().map(Option::unwrap_or_default).collect()
}

/// VERIFIED: cut toward zero, at most 2,000,000,000 on each side.
fn whole(amount: f64) -> i32 {
    const MOST: f64 = 2_000_000_000.0;
    amount.clamp(-MOST, MOST) as i32
}

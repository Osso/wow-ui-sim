//! Camelot 70707 SpellEffect rows for starter descriptions. See R88h156.
use super::{SimState, effect::Effect};

fn effect(spell_id: u32, index: u32) -> Option<Effect> {
    Some(match (spell_id, index) {
        (78, 1) => Effect::base(11.0), // 679166: additive weapon damage.
        (133, 1) => Effect::scaled_by_spell_power(18.0, 0.42899999022), // 679020
        (133, 2) => Effect {
            period: Some(2.0),
            ..Effect::base(1.0)
        }, // 679021
        (331, 1) => Effect::scaled_by_spell_power(39.0, 0.42899999022), // 679574
        (585, 1) => Effect::scaled_by_spell_power(15.0, 0.42899999022), // 678981
        (686, 1) => Effect::scaled_by_spell_power(13.0, 0.48600000143), // 679275
        (1752, 1) => Effect::base(3.0), // 680897: additive weapon damage.
        (1752, 2) => Effect::base(1.0), // 680898: combo points.
        (5176, 1) => Effect::scaled_by_spell_power(15.0, 0.42899999022), // 683786
        _ => return None,
    })
}

pub(super) fn amount(sim: &SimState, spell_id: u32, index: u32) -> Option<f64> {
    Some(effect(spell_id, index)?.amount(sim))
}

pub(super) fn periodic_total(sim: &SimState, spell_id: u32, index: u32) -> Option<f64> {
    effect(spell_id, index)?.periodic_total(sim, duration(spell_id)?)
}

pub(super) fn duration(spell_id: u32) -> Option<f64> {
    (spell_id == 133).then_some(4.0) // SpellMisc 314166 references SpellDuration 35.
}

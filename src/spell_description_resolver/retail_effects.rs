//! Retail 70783 SpellEffect, SpellMisc and SpellDuration rows (R88h154).
use super::{SimState, player_attack_power};

struct Effect {
    base: f64,
    spell_coefficient: f64,
    attack_coefficient: f64,
    period: Option<f64>,
}

impl Effect {
    const fn base(base: f64) -> Self {
        Self {
            base,
            spell_coefficient: 0.0,
            attack_coefficient: 0.0,
            period: None,
        }
    }

    const fn spell_power(coefficient: f64) -> Self {
        Self {
            spell_coefficient: coefficient,
            ..Self::base(0.0)
        }
    }

    const fn attack_power(coefficient: f64) -> Self {
        Self {
            attack_coefficient: coefficient,
            ..Self::base(0.0)
        }
    }

    fn amount(&self, sim: &SimState) -> f64 {
        let spell_power = sim.player.stats.intellect;
        let attack_power = sim
            .player
            .effective_attack_power
            .map_or_else(|| player_attack_power(sim), |power| power.main_hand);
        // INFERRED preview: show the magnitude of a slow without a signed debuff delta.
        (self.base + spell_power * self.spell_coefficient + attack_power * self.attack_coefficient)
            .abs()
    }
}

fn effect(spell_id: u32, index: u32) -> Option<Effect> {
    // Effect indexes in a description start at one. Pinned row IDs are listed below.
    Some(match (spell_id, index) {
        (356995, 1) => Effect {
            period: Some(1.0),
            ..Effect::spell_power(1.58510005474)
        }, // 891202
        (370898, 1) => Effect::base(-50.0), // 982471
        (364343, 1) => Effect::spell_power(2.40000009537), // 904256
        (364343, 2) => Effect::base(70.0),  // 904257
        (204021, 1) => Effect::base(40.0),  // 301059
        (204021, 2) => Effect::attack_power(4.15999984741), // 301062
        (207771, 5) => Effect {
            period: Some(1.0),
            ..Effect::attack_power(0.3219999969)
        }, // 1083817
        (325464, 1) => Effect::attack_power(1.98089003563), // 815761
        (222026, 1) => Effect::attack_power(1.39307999611), // 331347
        (66196, 1) => Effect::attack_power(1.39307999611), // 60368
        _ => return None,
    })
}

pub(super) fn amount(sim: &SimState, spell_id: u32, index: u32) -> Option<f64> {
    Some(effect(spell_id, index)?.amount(sim))
}

pub(super) fn periodic_total(sim: &SimState, spell_id: u32, index: u32) -> Option<f64> {
    let effect = effect(spell_id, index)?;
    let ticks = (duration(spell_id)? / effect.period?).floor();
    Some(effect.amount(sim) * ticks)
}

pub(super) fn duration(spell_id: u32) -> Option<f64> {
    match spell_id {
        356995 | 370898 => Some(3.0), // SpellDuration row 27
        207771 => Some(12.0),         // SpellDuration row 29
        _ => None,
    }
}

pub(super) const FROST_STRIKE_VARIABLES: &[(&str, &str)] = &[
    // SpellXDescriptionVariables 879 links Frost Strike to SpellDescriptionVariables 609.
    ("2hDamage", "$325464s1"),
    ("dualWieldDamage", "$222026s1+$66196s1"),
];

pub(super) fn has_offhand_weapon(sim: &SimState) -> bool {
    const OFFHAND_SLOT: i32 = 17;
    let Some(item) = sim.player.equipped_items.get(&OFFHAND_SLOT) else {
        return false;
    };
    const WEAPON_ITEM_CLASS: u8 = 2;
    sim.item_info(item.item_id)
        .is_some_and(|info| info.item_class == Some(WEAPON_ITEM_CLASS))
}

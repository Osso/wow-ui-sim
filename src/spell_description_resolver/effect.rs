use super::{SimState, player_attack_power};

pub(super) struct Effect {
    pub(super) base: f64,
    pub(super) spell_coefficient: f64,
    pub(super) attack_coefficient: f64,
    pub(super) period: Option<f64>,
}

impl Effect {
    pub(super) const fn base(base: f64) -> Self {
        Self {
            base,
            spell_coefficient: 0.0,
            attack_coefficient: 0.0,
            period: None,
        }
    }

    pub(super) const fn scaled_by_spell_power(base: f64, spell_coefficient: f64) -> Self {
        Self {
            spell_coefficient,
            ..Self::base(base)
        }
    }

    #[cfg(feature = "client-retail")]
    pub(super) const fn attack_power(coefficient: f64) -> Self {
        Self {
            attack_coefficient: coefficient,
            ..Self::base(0.0)
        }
    }

    pub(super) fn amount(&self, sim: &SimState) -> f64 {
        let spell_power = sim.player.stats.intellect;
        let attack_power = sim
            .player
            .effective_attack_power
            .map_or_else(|| player_attack_power(sim), |power| power.main_hand);
        // INFERRED preview: show the magnitude of a slow without a signed debuff delta.
        (self.base + spell_power * self.spell_coefficient + attack_power * self.attack_coefficient)
            .abs()
    }

    pub(super) fn periodic_total(&self, sim: &SimState, duration: f64) -> Option<f64> {
        let ticks = (duration / self.period?).floor();
        Some(self.amount(sim) * ticks)
    }
}

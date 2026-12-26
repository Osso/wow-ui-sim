use super::{SimState, player_attack_power};

pub(super) struct Effect {
    pub(super) base: f64,
    pub(super) spell_coefficient: f64,
    pub(super) attack_coefficient: f64,
    pub(super) period: Option<f64>,
    /// Forever 70707 `EffectRealPointsPerLevel`; added per player level.
    pub(super) points_per_level: f64,
}

impl Effect {
    pub(super) const fn base(base: f64) -> Self {
        Self {
            base,
            spell_coefficient: 0.0,
            attack_coefficient: 0.0,
            period: None,
            points_per_level: 0.0,
        }
    }

    #[cfg(feature = "client-wowforever")]
    pub(super) const fn per_level(base: f64, points_per_level: f64) -> Self {
        Self {
            points_per_level,
            ..Self::base(base)
        }
    }

    pub(super) const fn scaled_by_spell_power(base: f64, spell_coefficient: f64) -> Self {
        Self {
            spell_coefficient,
            ..Self::base(base)
        }
    }

    #[cfg(feature = "retail-12-1-5")]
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
        (self.base
            + self.points_per_level * sim.player.level as f64
            + spell_power * self.spell_coefficient
            + attack_power * self.attack_coefficient)
            .abs()
    }

    /// VERIFIED (answer 317): no whole ticks, and the total is cut to an integer. INFERRED: in
    /// 32 bits, as the amounts of the tables, so that 2.8 * 25 is 70 and not 69.
    pub(super) fn periodic_total(&self, sim: &SimState, duration: f64) -> Option<f64> {
        let total = self.amount(sim) as f32 * duration as f32 / self.period? as f32;
        Some(f64::from(total.trunc()))
    }
}

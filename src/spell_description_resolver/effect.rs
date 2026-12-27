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

    /// With its sign, as `${...}` needs it. The base is a whole number for every amount (VERIFIED,
    /// answers 320 and 323), an exact .5 to the even one; the part of the level is not rounded.
    pub(super) fn amount(&self, sim: &SimState) -> f64 {
        let spell_power = sim.player.stats.intellect;
        let attack_power = sim
            .player
            .effective_attack_power
            .map_or_else(|| player_attack_power(sim), |power| power.main_hand);
        self.base.round_ties_even()
            + self.points_per_level * sim.player.level as f64
            + spell_power * self.spell_coefficient
            + attack_power * self.attack_coefficient
    }

    /// VERIFIED (answers 319, 323): no whole ticks, and 32 bits in this order. The amount is the
    /// one of `$s`, so 25 ticks of 2.8 are 75.
    pub(super) fn periodic_total(&self, sim: &SimState, duration: f64) -> Option<f64> {
        let ticks = duration as f32 / self.period? as f32;
        Some(f64::from(ticks * self.amount(sim) as f32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_periodic_total_uses_the_rounded_amount() {
        let sim = SimState::default();
        let total = |base, period, duration| {
            Effect {
                period: Some(period),
                ..Effect::base(base)
            }
            .periodic_total(&sim, duration)
            .unwrap()
        };
        assert_eq!(total(2.8, 1.0, 25.0), 75.0);
        assert_eq!(total(-2.5, 1.0, 10.0), -20.0);
        assert!((total(17.0, 5.2, 18.0) - 58.846).abs() < 0.001);
    }
}

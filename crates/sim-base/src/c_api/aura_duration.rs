use crate::lua_api::game_data::AuraInfo;

/// Recast metadata, independent of an active aura's current duration.
/// No production records are seeded; the explicit cap is an inferred policy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpellAuraDuration {
    pub base_duration_seconds: f64,
    pub max_carryover_seconds: f64,
}

impl SpellAuraDuration {
    pub fn is_valid(self) -> bool {
        self.base_duration_seconds.is_finite()
            && self.base_duration_seconds >= 0.0
            && self.max_carryover_seconds.is_finite()
            && self.max_carryover_seconds >= 0.0
    }

    pub fn carryover(self, aura: &AuraInfo, now: f64) -> Option<f64> {
        // User-approved default, not native evidence.
        if aura.duration == 0.0 || aura.expiration_time == 0.0 {
            return None;
        }
        Some(
            (aura.expiration_time - now)
                .max(0.0)
                .min(self.max_carryover_seconds),
        )
    }

    pub fn refresh_duration(self, aura: &AuraInfo, now: f64) -> Option<f64> {
        let duration = self.base_duration_seconds + self.carryover(aura, now)?;
        duration.is_finite().then_some(duration)
    }
}

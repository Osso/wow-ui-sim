#[derive(Debug, Clone, Copy, Default)]
pub struct GlancingInputs {
    pub main_hand_or_form_base_skill: u32,
    pub main_hand_or_form_skill_modifier: i32,
    pub adjusted_mode: bool,
    // None represents a missing class record; no class IDs are inferred.
    pub class_glancing_field: Option<i32>,
}

pub struct GlancingTarget {
    pub skill: f64,
    pub defense: f64,
    pub level: f64,
    pub adjusted_mode: bool,
    pub class_adjusted: bool,
}

impl GlancingTarget {
    fn capped_difference(&self) -> f64 {
        self.defense - self.skill.min(5.0 * self.level)
    }

    pub fn chance(&self) -> f64 {
        let mut chance = 0.10 + 0.02 * self.capped_difference();
        if self.class_adjusted && self.level > 10.0 {
            chance += (0.03 * (self.level - 10.0)).min(0.60);
        }
        chance.clamp(0.0, 1.0)
    }

    pub fn penalty(&self) -> f64 {
        let difference = if self.adjusted_mode {
            self.defense - self.skill
        } else {
            self.capped_difference()
        };
        let (mut low, mut high) = (1.30 - 0.05 * difference, 1.20 - 0.03 * difference);
        let low_ceiling = if self.class_adjusted {
            low -= 0.70;
            high -= 0.30;
            0.60
        } else {
            0.91
        };
        if !self.adjusted_mode && difference > 10.0 {
            low += 0.10;
            high += 0.10;
        }
        1.0 - (low.clamp(0.01, low_ceiling) + high.clamp(0.20, 0.99)) / 2.0
    }
}

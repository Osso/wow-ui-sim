/// One rule. The values are those of the generator.
#[derive(Clone, Copy, Debug)]
#[repr(u16)]
pub enum SpellRangeRule {
    Melee = 1,
    HidesCost = 2,
    UsesAllPower = 4,
    /// The range has no text of its own.
    HidesRange = 8,
}

/// Whole yards. A range with a maximum of 0 has no text.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct YardRange {
    pub minimum: u16,
    pub maximum: u16,
}

impl YardRange {
    /// The generator cuts larger maxima to this one.
    pub fn is_unlimited(self) -> bool {
        self.maximum == 50_000
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SpellRange {
    pub rules: u16,
    pub hostile: YardRange,
    pub friendly: YardRange,
}

impl SpellRange {
    pub fn has(&self, rule: SpellRangeRule) -> bool {
        self.rules & rule as u16 != 0
    }
}

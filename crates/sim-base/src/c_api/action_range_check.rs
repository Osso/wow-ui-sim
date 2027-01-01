use rilua::Val;
use std::collections::BTreeMap;

/// The entries by absolute action slot, or by spell for `C_Spell.EnableSpellRangeCheck`: two lists with
/// one counter (VERIFIED). A slot keeps its entry when its content changes.
pub type RangeChecks = BTreeMap<u32, RangeCheck>;

#[derive(Debug, Default)]
pub struct RangeCheck {
    /// +1 for each enable and -1 for each disable. Negative after a disable too many; the sweep
    /// checks such an entry too (VERIFIED on Retail, Mists, PTR and Forever).
    pub count: i32,
    /// What the last event said.
    sent: Option<RangeState>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RangeState {
    in_range: bool,
    checks_range: bool,
}

impl RangeState {
    /// The values of the event for a slot or a spell.
    pub fn payload(self, id: u32) -> [Val; 3] {
        [
            Val::Num(id.into()),
            Val::Bool(self.in_range),
            Val::Bool(self.checks_range),
        ]
    }
}

impl RangeCheck {
    /// Record a check. The result is the state to send: that of the first check, of a changed one
    /// and of a forced one. Without a check, `in_range` keeps its old value.
    pub fn update(&mut self, in_range: Option<bool>, forced: bool) -> Option<RangeState> {
        let old = self.sent;
        let next = RangeState {
            in_range: in_range.unwrap_or(old.is_some_and(|old| old.in_range)),
            checks_range: in_range.is_some(),
        };
        self.sent = Some(next);
        (forced || old != Some(next)).then_some(next)
    }
}

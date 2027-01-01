//! NON-NATIVE host-supplied rows for `C_TooltipInfo.GetQuestPartyProgress`.
//!
//! VERIFIED (private-tooltip318-20261212/answer.md:18): native rows are
//! built from live party quest-progress state; no host-supplied rows are
//! read beyond the 3 args. The simulator has no live party quest-progress
//! model and does not invent one. An absent snapshot is not replaced with
//! inferred party or objective data. This snapshot is a recorded gap, not
//! native parity.

#[derive(Debug, Clone, Default)]
pub struct QuestPartyProgressSnapshot {
    /// Title text and RGB supplied for the optional type-17 row.
    pub title: Option<QuestPartyProgressText>,
    pub participants: Vec<QuestPartyProgressParticipant>,
}

#[derive(Debug, Clone)]
pub struct QuestPartyProgressParticipant {
    /// The host supplies the participant grouping and name condition.
    pub heading: Option<QuestPartyProgressHeading>,
    /// The host supplies whether this participant is removed by the native
    /// `ignoreActivePlayer` query flag; no identity predicate is inferred.
    pub exclude_when_ignoring_active_player: bool,
    pub rows: Vec<QuestPartyProgressRow>,
}

#[derive(Debug, Clone)]
pub struct QuestPartyProgressHeading {
    pub name: String,
    pub guid: String,
    pub color: (f64, f64, f64),
}

#[derive(Debug, Clone)]
pub struct QuestPartyProgressText {
    pub text: String,
    pub color: (f64, f64, f64),
}

#[derive(Debug, Clone)]
pub struct QuestPartyProgressRow {
    pub text: String,
    pub color: (f64, f64, f64),
    pub completed: bool,
    pub num_required: Option<i32>,
    pub num_fulfilled: Option<i32>,
    pub progress_bar_percent: Option<f64>,
}

use std::collections::HashMap;

/// A supplied action record and its optional successful visualization lookup.
#[derive(Clone, Debug, PartialEq)]
pub struct ActionVisualizationRecord {
    pub identity: String,
    pub visualization_value: Option<u32>,
}

/// Empty inputs mean unavailable records/installed object, not native defaults.
/// Events, tooltip ownership, combat and taint policy remain UNKNOWN; no extra
/// effects are modeled beyond the recovered local stores.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpellRangeVisualizationState {
    pub installed_object_identity: Option<String>,
    pub records: HashMap<u32, ActionVisualizationRecord>,
    /// Native converted slot, zero-based. Leave preserves it.
    pub stored_slot: Option<u32>,
    pub value: u32,
    pub enabled: bool,
}

impl SpellRangeVisualizationState {
    /// VERIFIED WM103b: the reader used by the range-visualization builder.
    /// It tests the flag first, then rejects a zero value even when the flag
    /// is set, and never reads the stored slot.
    ///
    /// UNKNOWN - builder gameplay effect: whether the resolved record changes
    /// the cursor, reticle, action button or tooltip is outside WM103b's
    /// windows. Nothing consumes this override yet; this method is the named
    /// seam to the future range-visualization model.
    pub fn range_visualization_override(&self) -> Option<u32> {
        if !self.enabled || self.value == 0 {
            return None;
        }
        Some(self.value)
    }
}

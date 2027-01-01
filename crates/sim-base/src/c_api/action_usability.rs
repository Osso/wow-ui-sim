/// Host-supplied classification used by action-button presentation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActionUsability {
    #[default]
    Usable,
    InsufficientPower,
    Unusable,
}

/// What the usability events report (answer 186). `cached` holds the result of each slot at
/// the last refresh. A slot that no refresh has read counts as unusable (INFERRED).
#[derive(Debug, Default)]
pub struct UsabilityWatch {
    pub dirty: bool,
    pub cached: Vec<ActionUsability>,
}

impl UsabilityWatch {
    /// Call after a change that can change a result. Many calls make one refresh.
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }
}

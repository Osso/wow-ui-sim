/// The state of one model index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuxSlot {
    Free,
    Used,
    /// The client frees the index later, not inside the call.
    Destroyed,
}

//! Inferred private warning placement: public requests target the separately registered frame.

use super::AnchorBinding;

#[derive(Clone)]
pub struct WarningRequest {
    pub parent: u64,
    pub binding: Option<AnchorBinding>,
}

/// Per-environment typed inputs; canonical frame tables are already pinned by the frame registry.
#[derive(Default)]
pub struct WarningPlacement {
    pub request: Option<WarningRequest>,
    pub frame: Option<u64>,
}

//! Forever 70707 PingManagerSecureDocumentation.lua:131,149.
//! INFERRED: supplied world intersection at a cursor location replaces unavailable geometry.
use super::sends::PingPendingTarget;

#[derive(Debug, Clone)]
pub struct WorldHit {
    pub cursor: (f32, f32),
    pub target: PingPendingTarget,
}

#[derive(Debug, Default)]
pub struct WorldHits(pub Vec<WorldHit>);

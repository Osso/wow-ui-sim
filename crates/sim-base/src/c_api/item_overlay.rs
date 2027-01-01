//! Scenario-supplied classifications used by the item overlay.
pub mod owned_context;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ItemOverlayFlag {
    Corrupted,
    Cosmetic,
    Conduit,
    Curio,
    Relic,
    Decor,
}

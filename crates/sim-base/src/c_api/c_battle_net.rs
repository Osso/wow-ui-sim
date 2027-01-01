#[cfg(any(feature = "bnet-chat", feature = "client-wrath"))]
pub mod outgoing;

/// Local account presence commands. Remote presence propagation is unmodeled.
/// One status value, so AFK and DND are never both true. VERIFIED on Retail (clean-room answer
/// 191); INFERRED on the other clients.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Presence {
    #[default]
    Available,
    Afk,
    Dnd,
}

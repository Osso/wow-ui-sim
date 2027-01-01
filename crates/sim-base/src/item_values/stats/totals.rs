/// The order is that of the changes in a comparison (answers 339, 3 d, and 661, 15).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TotalKind {
    DamagePerSecond,
    /// Armor is the first. The resistances follow it on Retail (VERIFIED), PTR and Forever (INFERRED), and are the
    /// last on the older clients (INFERRED).
    Stat(u16),
    /// The name of the socket type.
    Socket(String),
}

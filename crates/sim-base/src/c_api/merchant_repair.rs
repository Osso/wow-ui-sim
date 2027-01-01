/// Supplied result of the resolved merchant/player discount predicate.
#[derive(Clone, Copy, Debug)]
pub enum RepairDiscount {
    FactionTier(u8),
    RaceFlag,
}

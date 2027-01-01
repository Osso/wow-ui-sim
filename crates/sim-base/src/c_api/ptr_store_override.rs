/// Neutral host inputs, not a simulation of the unknown native writers.
#[derive(Debug, Default)]
pub struct CatalogShopInteraction {
    pub mode: i32,
    /// Raw bytes preserve native byte-for-byte matching, including empty strings.
    pub session: Vec<u8>,
}

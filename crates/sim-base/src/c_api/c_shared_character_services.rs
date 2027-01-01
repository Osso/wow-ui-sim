/// Host-supplied result of the native qualifying-promotion check.
#[derive(Debug, Default, Clone)]
pub struct SharedCharacterServicesState {
    pub has_free_promotional_upgrade: bool,
    /// Supplied upgrade inventory keyed by boost type (INFERRED from the original Glue consumer).
    pub upgrade_distributions: std::collections::BTreeMap<i32, u32>,
}

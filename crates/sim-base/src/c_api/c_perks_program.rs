/// INFERRED R88ep: the unsupplied account state is unknown. The simulator uses
/// an empty catalog, zero currency, and disabled request conditions by default.
#[derive(Debug, Default)]
pub struct PerksProgramState {
    pub vendor_items: Vec<serde_json::Value>,
    #[cfg(feature = "client-wowforever")]
    pub categories: Vec<super::c_perks_categories::SuppliedCategory>,
    pub currency_amount: i64,
    pub pending_chest_rewards: Vec<serde_json::Value>,
    pub feature_enabled: bool,
    pub client_available: bool,
    pub frozen_item: Option<u32>,
    pub dragged_item: Option<u32>,
    pub attack_toggle: bool,
    pub mount_toggle: bool,
    pub requests: Vec<serde_json::Value>,
}

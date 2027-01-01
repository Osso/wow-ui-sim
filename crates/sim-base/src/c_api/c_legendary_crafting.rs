/// Supplied shared-interaction state read by `CloseRuneforgeInteraction`.
///
/// The simulator has no runeforge open path; hosts supply the current target.
#[derive(Debug, Default)]
pub struct RuneforgeInteraction {
    /// Current `Enum.PlayerInteractionType`; zero means none.
    pub interaction_type: i32,
    /// Primary target identity; empty means none.
    pub target_guid: String,
    /// Whether the runeforge close callback is installed on the current target.
    pub close_callback_installed: bool,
    pub transport_available: bool,
    /// Close requests handed to transport; not server acceptance.
    pub submitted_close_requests: u32,
}

/// Host observations, not inferred native item eligibility (R88h129).
#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct RuneforgeAvailability {
    pub currencies: Vec<u32>,
    pub modifier_items: Vec<u32>,
    pub base_items: Vec<u32>,
    pub legendary_items: Vec<u32>,
    pub max_level_items: Vec<u32>,
    pub base_costs: std::collections::BTreeMap<u32, Vec<CurrencyCost>>,
    pub upgrade_offers: Vec<UpgradeOffer>,
    pub powers: std::collections::BTreeMap<u32, RuneforgePower>,
    /// The powers of the client that the player can use.
    pub owned_powers: Vec<u32>,
    /// The power and the modifiers of each legendary item.
    #[cfg(modern_retail_api)]
    pub components: std::collections::BTreeMap<u32, RuneforgeComponents>,
}

#[cfg(modern_retail_api)]
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuneforgeComponents {
    #[serde(rename = "powerID")]
    power_id: u32,
    modifiers: Vec<u32>,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CurrencyCost {
    #[serde(rename = "currencyID")]
    currency_id: u32,
    amount: u32,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpgradeOffer {
    pub legendary_item_id: u32,
    pub upgrade_item_id: u32,
    pub costs: Vec<CurrencyCost>,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuneforgePower {
    #[serde(rename = "runeforgePowerID")]
    pub runeforge_power_id: u32,
    pub state: u32,
    pub name: String,
    #[serde(rename = "descriptionSpellID")]
    pub description_spell_id: u32,
    pub description: String,
    pub source: Option<String>,
    #[serde(rename = "iconFileID")]
    pub icon_file_id: u32,
    pub spec_name: Option<String>,
    pub matches_spec: bool,
    pub matches_covenant: bool,
    #[serde(rename = "covenantID")]
    pub covenant_id: Option<u32>,
    pub slots: Vec<String>,
}

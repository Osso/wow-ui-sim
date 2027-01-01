use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ServiceCatalog {
    pub reset_quotes: BTreeMap<u32, CostQuote>,
    pub research_quotes: Vec<ResearchQuote>,
    pub vendors: BTreeMap<u32, Vendor>,
}

#[derive(Debug, Default, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CostQuote {
    pub gold_cost: u64,
    pub currency_costs: Vec<CurrencyCost>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CurrencyCost {
    pub currency_type: u32,
    pub currency_quantity: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ResearchKey {
    pub talent_id: u32,
    pub research_rank: u32,
    pub tree_id: u32,
    pub point_index: u32,
    pub is_respec: bool,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ResearchQuote {
    pub key: ResearchKey,
    pub cost: CostQuote,
    pub duration_secs: u32,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Vendor {
    pub creature_name: String,
    pub zone_name: Option<String>,
    pub currency_type: Option<u32>,
    pub cost: Option<u64>,
}

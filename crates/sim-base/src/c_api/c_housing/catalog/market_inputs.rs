//! Host inputs for the catalog market and filter controls.
use super::HousingCatalogEntryID;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct MarketInputs {
    pub cart_limit: u32,
    pub refund_times: HashMap<HousingCatalogEntryID, i64>,
    pub filter_groups: Vec<FilterGroup>,
}

impl Default for MarketInputs {
    fn default() -> Self {
        Self {
            // Existing offline scenario default, not a native limit.
            cart_limit: 20,
            refund_times: HashMap::new(),
            filter_groups: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterGroup {
    #[serde(rename = "groupID")]
    pub group_id: i32,
    pub group_name: String,
    pub tags: Vec<FilterTag>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterTag {
    #[serde(rename = "tagID")]
    pub tag_id: i32,
    pub tag_name: String,
    pub order_index: i32,
    pub any_associated_entries: bool,
}

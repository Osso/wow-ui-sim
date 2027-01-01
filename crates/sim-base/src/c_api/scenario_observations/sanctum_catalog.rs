use std::collections::{BTreeMap, BTreeSet};

// VERIFIED R88h151: this cost currency is excluded independently of balances.
const ANIMA_CURRENCY_ID: u32 = 1813;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct SanctumCatalog {
    #[serde(rename = "treeIDs")]
    tree_ids: Vec<u32>,
    trees: BTreeMap<u32, TreeMetadata>,
    costs: BTreeMap<u32, Vec<TalentCost>>,
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TreeMetadata {
    pub feature_type: u32,
    pub ui_order: i32,
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TalentCost {
    #[serde(rename = "currencyID")]
    currency_id: u32,
    quantity: i64,
}

impl SanctumCatalog {
    pub fn feature_rows(&self) -> Vec<(u32, TreeMetadata)> {
        self.tree_ids
            .iter()
            .filter_map(|id| self.trees.get(id).map(|row| (*id, *row)))
            .collect()
    }

    pub fn soul_currency_ids(&self) -> BTreeSet<u32> {
        self.tree_ids
            .iter()
            .filter_map(|id| self.costs.get(id))
            .flatten()
            .filter(|cost| cost.qualifies_as_soul_currency())
            .map(|cost| cost.currency_id)
            .collect()
    }
}

impl TalentCost {
    fn qualifies_as_soul_currency(&self) -> bool {
        self.quantity > 0 && !matches!(self.currency_id, 0 | ANIMA_CURRENCY_ID)
    }
}

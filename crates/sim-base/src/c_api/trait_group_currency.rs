//! WM102 group selection with explicitly supplied, already-resolved currency inputs.
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct RankedNode {
    pub node_id: i32,
    pub rank: u32,
}

/// UNKNOWN native cost/holdings acquisition seam. Values are explicit resolved
/// signed-32 amounts, not inferred per-rank costs or fabricated player holdings.
#[derive(Clone, Debug)]
pub struct CurrencyAmounts {
    pub quantity: i32,
    pub max_quantity: Option<i32>,
    pub spent: i32,
    pub spent_in_tree: Option<i32>,
}

#[derive(Clone, Debug, Default)]
pub struct ConfigCurrencyInputs {
    pub nodes: Vec<RankedNode>,
    /// Supplied accumulator bucket/chain order; never request order or sorting.
    pub accumulator_order: Vec<i32>,
    pub amounts: HashMap<(i32, i32), CurrencyAmounts>,
}

#[derive(Clone, Debug, Default)]
pub struct GroupCurrencyState {
    pub configs: HashMap<i32, ConfigCurrencyInputs>,
    pub group_trees: HashMap<i32, i32>,
    pub node_groups: HashMap<i32, Vec<i32>>,
    /// Supplied tree-currency provider order, independent of group request order.
    pub tree_currencies: HashMap<i32, Vec<i32>>,
}

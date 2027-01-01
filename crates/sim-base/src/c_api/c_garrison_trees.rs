//! Server-input garrison tree catalog and active tree context.
//!
//! This models the three 7.2.5 tree queries, not tree progression/research or a
//! historical Legion catalog. Unknown class/type pairs return no values, matching
//! the current cached API documentation's MayReturnNothing contract.

use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct GarrisonTalentTree {
    pub garrison_type: i64,
    pub class_id: i64,
    pub friendship_faction_id: Option<i64>,
}

#[derive(Clone, Debug, Default)]
pub struct GarrisonTrees {
    pub current_tree_id: Option<i64>,
    /// IDs are returned in ascending order; no native catalog-order claim.
    pub catalog: BTreeMap<i64, GarrisonTalentTree>,
}

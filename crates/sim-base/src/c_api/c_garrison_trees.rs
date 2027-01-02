//! The selected garrison talent tree and the friendship factions of the trees. Both
//! come from the server: `GarrTalentTree` has no faction column.

use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub struct GarrisonTrees {
    pub current_tree_id: Option<i64>,
    pub friendship_factions: BTreeMap<i64, i64>,
}

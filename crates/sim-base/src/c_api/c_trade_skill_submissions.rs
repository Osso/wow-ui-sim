//! INFERRED: pending client-side crafting and profession-respec requests.
//! Server validation, crafting outcomes and specialization refunds are supplied externally.
use crate::c_api::crafting_reagents::{CraftingReagentInfo, ItemSlotModification};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CraftTarget {
    Enchant {
        recipe: i32,
        casts: i32,
        item: Option<String>,
    },
    Salvage {
        recipe: i32,
        casts: i32,
        item: String,
    },
    Recraft {
        item: String,
    },
    RecraftOrder {
        order: String,
        item: String,
    },
}

#[derive(Debug, Clone)]
pub struct CraftRequest {
    pub target: CraftTarget,
    pub allocations: Option<Vec<CraftingReagentInfo>>,
    pub removed_modifications: Option<Vec<ItemSlotModification>>,
    pub concentration: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RespecDecision {
    Confirm(i32),
    Cancel(i32),
}

#[derive(Debug, Clone, Default)]
pub struct SubmissionState {
    pub respec: Option<(i32, bool)>,
    pub respec_decision_start: usize,
    pub nearby: HashSet<i32>,
    /// Incoming crafter orders, independent of locally placed customer orders.
    pub recraft_order_targets: HashMap<String, String>,
    pub pending_respec: Vec<RespecDecision>,
    pub pending_crafts: Vec<CraftRequest>,
}

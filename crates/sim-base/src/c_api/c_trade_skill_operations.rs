//! INFERRED: exact supplied profession-operation snapshots, keyed by the allocation context.
use crate::c_api::crafting_reagents::CraftingReagentInfo;
use std::collections::HashMap;

pub type Numbers = Vec<(&'static str, f64)>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Context {
    Item(Option<String>),
    Order(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CraftKey {
    pub recipe: i32,
    pub allocations: Vec<CraftingReagentInfo>,
    pub context: Context,
    pub concentration: bool,
}

#[derive(Debug, Clone)]
pub struct BonusStat {
    pub name: String,
    pub description: String,
    pub numbers: Numbers,
}

#[derive(Debug, Clone)]
pub struct Operation {
    pub numbers: Numbers,
    pub quality_craft: Option<bool>,
    pub bonuses: Vec<BonusStat>,
}

#[derive(Debug, Clone, Default)]
pub struct OperationInputs {
    pub crafting: HashMap<CraftKey, Operation>,
    pub gathering: HashMap<i32, Operation>,
}

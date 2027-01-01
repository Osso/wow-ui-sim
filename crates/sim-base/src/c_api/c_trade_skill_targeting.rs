use crate::c_api::crafting_reagents::{CraftingReagent, CraftingReagentInfo};
use std::collections::HashMap;

pub type Allocations = Vec<CraftingReagentInfo>;
pub type BonusKey = (i32, i32, Allocations, Option<String>);
pub type EnchantKey = (i32, Option<Allocations>);

#[derive(Debug, Clone, Default)]
pub struct TargetingInputs {
    pub original_abilities: HashMap<String, i32>,
    pub recraft_items: HashMap<i32, Vec<String>>,
    pub enchant_items: HashMap<EnchantKey, Vec<String>>,
    pub hide_unowned: HashMap<i32, (bool, bool)>,
    pub salvage_items: HashMap<i32, Vec<i32>>,
    pub slot_status: HashMap<(i32, i32, i32), (bool, String)>,
    pub difficulty: HashMap<(i32, Allocations), String>,
    pub bonuses: HashMap<BonusKey, Vec<String>>,
    pub recraft_validity: HashMap<(String, CraftingReagent), bool>,
}

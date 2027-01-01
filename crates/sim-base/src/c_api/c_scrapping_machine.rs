use std::collections::{BTreeMap, HashSet};

#[derive(Default)]
pub struct ScrappingSelection {
    pub spell_id: u32,
    pub eligible: HashSet<u32>,
    pub slots: BTreeMap<u32, (i32, i32, u32)>,
    pub active: Option<u32>,
}

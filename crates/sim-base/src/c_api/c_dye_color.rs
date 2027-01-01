use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub struct DyeColorState {
    pub categories: BTreeMap<i32, String>,
    pub colors: BTreeMap<i32, DyeColorRecord>,
    pub item_colors: BTreeMap<u32, Vec<i32>>,
}

#[derive(Clone, Debug)]
pub struct DyeColorRecord {
    pub category_id: i32,
    pub name: String,
    pub sort_order: i32,
    pub swatch_start: [f64; 3],
    pub swatch_end: [f64; 3],
    pub item_id: Option<u32>,
}

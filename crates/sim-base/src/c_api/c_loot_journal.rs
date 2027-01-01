#[derive(Clone, Debug, Default)]
pub struct ItemSetCatalog {
    pub sets: Vec<ItemSet>,
}

#[derive(Clone, Debug)]
pub struct ItemSet {
    pub set_id: u32,
    pub name: String,
    pub item_level: u32,
    pub class_id: Option<u32>,
    pub spec_id: Option<u32>,
    pub items: Vec<ItemSetItem>,
}

#[derive(Clone, Debug)]
pub struct ItemSetItem {
    pub item_id: u32,
    pub icon: u32,
    pub slot: u32,
    pub inv_type: u32,
}

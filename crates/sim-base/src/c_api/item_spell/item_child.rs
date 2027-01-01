#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemChildEquipment {
    /// Zero-based slot selector from the native row.
    pub slot_index: i32,
    /// ChildItemID from the supplied row.
    pub child_item_id: u32,
}

pub(crate) fn default_child_equipment() -> std::collections::HashMap<u32, Vec<ItemChildEquipment>> {
    let mut result = std::collections::HashMap::<u32, Vec<ItemChildEquipment>>::new();
    for &(parent, child_item_id, slot_index) in sim_data::item_children::ITEM_CHILDREN {
        result.entry(parent).or_default().push(ItemChildEquipment {
            slot_index,
            child_item_id,
        });
    }
    result
}

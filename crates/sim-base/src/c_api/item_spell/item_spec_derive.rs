//! Derived item-specialization records (WM42 and its structural-trait
//! follow-up) built from build-70391 DB2 rows.
//!
//! Rule and override traversal uses CSV row order; native order is UNKNOWN,
//! so this order is INFERRED.

use sim_data::item_spec_inputs::ITEMS;

/// ItemSparse and Item fields read by the builder.
#[derive(Debug, Clone, Copy)]
pub struct ItemSpecInput {
    pub class: u8,
    pub subclass: u8,
    pub inventory_type: u8,
    pub allowable_classes: i32,
    /// GemProperties.Type selected by ItemSparse.Gem_properties.
    pub gem_type: u32,
    /// ItemSparse.StatModifier_bonusStat slots; -1 is empty.
    pub stats: [i8; 10],
}

pub type ItemRow = (u32, u8, u8, u8, i32, u32, [i8; 10], u8, bool);

pub fn find_item_row(item_id: u32) -> Option<&'static ItemRow> {
    let index = ITEMS.binary_search_by_key(&item_id, |row| row.0).ok()?;
    Some(&ITEMS[index])
}

pub fn item_input(row: &ItemRow) -> ItemSpecInput {
    let &(_, class, subclass, inventory_type, allowable_classes, gem_type, stats, ..) = row;
    ItemSpecInput {
        class,
        subclass,
        inventory_type,
        allowable_classes,
        gem_type,
        stats,
    }
}

/// Item and ItemSparse metadata of a resident record.
pub fn item_spec_input(item_id: u32) -> Option<ItemSpecInput> {
    find_item_row(item_id).map(item_input)
}

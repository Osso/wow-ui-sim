//! How many of an item a player can have or wear: the unique-equipped flag and the limit category.

use sim_data_profile::item_rules::{LIMIT_CATEGORIES, UNIQUE_ITEMS};

/// ID, `Quantity`, name, and whether only equipped items count.
pub(crate) type LimitCategory = (u32, i32, &'static str, bool);

/// The unique-equipped flag and the limit category of the item.
pub(crate) fn uniqueness(item: u32) -> (bool, Option<&'static LimitCategory>) {
    let Ok(index) = UNIQUE_ITEMS.binary_search_by_key(&item, |row| row.0) else {
        return (false, None);
    };
    let (_, category, unique) = UNIQUE_ITEMS[index];
    let category = LIMIT_CATEGORIES
        .binary_search_by_key(&category, |row| row.0)
        .ok()
        .map(|index| &LIMIT_CATEGORIES[index]);
    (unique, category)
}

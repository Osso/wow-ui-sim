use crate::traits::{TRAIT_DEFINITION_DB, TRAIT_ENTRY_DB, TraitDefInfo};

/// The definition of a trait entry. `entry_id` is not the ID of a node or of a definition.
pub fn definition_of_entry(entry_id: u32) -> Option<&'static TraitDefInfo> {
    let definition_id = TRAIT_ENTRY_DB.get(&entry_id)?.definition_id;
    TRAIT_DEFINITION_DB.get(&definition_id)
}

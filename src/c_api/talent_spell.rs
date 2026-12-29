//! Shared talent-ID lookup for tooltip queries and cursor icons.

#[cfg(not(feature = "client-mists"))]
use crate::traits::TRAIT_NODE_DB;
use crate::traits::{TRAIT_DEFINITION_DB, TRAIT_ENTRY_DB, TraitDefInfo};

/// Mists talents are no traits: they have their own IDs.
#[cfg(feature = "client-mists")]
pub fn spell_id_for_talent(talent_id: u32, _selected_entry_id: Option<u32>) -> Option<u32> {
    super::mists_talents::talent_spell(talent_id)
}

#[cfg(not(feature = "client-mists"))]
pub fn spell_id_for_talent(talent_id: u32, selected_entry_id: Option<u32>) -> Option<u32> {
    if let Some(node) = TRAIT_NODE_DB.get(&talent_id) {
        let entry_id = selected_entry_id.or_else(|| node.entry_ids.first().copied())?;
        return spell_id_for_trait_entry(entry_id);
    }
    spell_id_for_trait_entry(talent_id).or_else(|| preferred_trait_spell_id(talent_id))
}

/// The definition of a trait entry. `entry_id` is not the ID of a node or of a definition.
pub(crate) fn definition_of_entry(entry_id: u32) -> Option<&'static TraitDefInfo> {
    let definition_id = TRAIT_ENTRY_DB.get(&entry_id)?.definition_id;
    TRAIT_DEFINITION_DB.get(&definition_id)
}

#[cfg(not(feature = "client-mists"))]
fn spell_id_for_trait_entry(entry_id: u32) -> Option<u32> {
    const MAX_DEFINITION_LINKS: usize = 8;
    let mut current_id = entry_id;
    for _ in 0..MAX_DEFINITION_LINKS {
        if let Some(spell_id) = preferred_trait_spell_id(current_id) {
            return Some(spell_id);
        }
        current_id = TRAIT_ENTRY_DB.get(&current_id)?.definition_id;
    }
    None
}

#[cfg(not(feature = "client-mists"))]
fn preferred_trait_spell_id(definition_id: u32) -> Option<u32> {
    trait_spell_id(TRAIT_DEFINITION_DB.get(&definition_id)?)
}

/// The visible spell, else the spell (INFERRED, clean room answer 401, a). None: a trait without a spell.
pub(crate) fn trait_spell_id(definition: &TraitDefInfo) -> Option<u32> {
    [definition.visible_spell_id, definition.spell_id]
        .into_iter()
        .find(|spell_id| *spell_id != 0)
}

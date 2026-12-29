//! Shared talent-ID lookup for tooltip queries and cursor icons.

#[cfg(not(feature = "client-mists"))]
use crate::traits::TRAIT_NODE_DB;
use crate::traits::{TRAIT_DEFINITION_DB, TRAIT_ENTRY_DB};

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

/// A tooltip selector is a trait entry ID, not a node or definition ID.
pub(crate) fn spell_id_for_entry(entry_id: u32) -> Option<u32> {
    let definition_id = TRAIT_ENTRY_DB.get(&entry_id)?.definition_id;
    preferred_trait_spell_id(definition_id)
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

fn preferred_trait_spell_id(definition_id: u32) -> Option<u32> {
    let definition = TRAIT_DEFINITION_DB.get(&definition_id)?;
    [
        definition.visible_spell_id,
        definition.overrides_spell_id,
        definition.spell_id,
    ]
    .into_iter()
    .find(|spell_id| *spell_id != 0)
}

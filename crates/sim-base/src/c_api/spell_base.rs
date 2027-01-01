//! Explicit specialization-specific base spell relationships.
//!
//! No live replacement dataset is seeded. An absent relationship means the
//! supplied spell is its own base, as documented by GetBaseSpell.

use std::collections::HashMap;

use crate::lua_api::SimState;
use crate::lua_api::globals::missing_surface::traits::player_spec_id;

#[derive(Debug, Default)]
pub struct BaseSpellRelationships {
    by_spec_and_spell: HashMap<(u32, u32), u32>,
}

impl BaseSpellRelationships {
    /// Install an explicit base relationship; callers supply actual base IDs,
    /// not another override to traverse or an identifier alias to reverse.
    pub fn set(&mut self, spec_id: u32, spell_id: u32, base_spell_id: u32) {
        self.by_spec_and_spell
            .insert((spec_id, spell_id), base_spell_id);
    }

    pub fn resolve(&self, spec_id: u32, spell_id: u32) -> u32 {
        self.by_spec_and_spell
            .get(&(spec_id, spell_id))
            .copied()
            .unwrap_or(spell_id)
    }
}

/// The base spell for the active specialization of the player, or the spell itself.
pub fn player_base_spell(sim: &SimState, spell_id: u32) -> u32 {
    player_spec_id(sim).map_or(spell_id, |spec_id| base_for_spec(sim, spec_id, spell_id))
}

/// A supplied relationship, else the spell that the given one overrides now. INFERRED: the same
/// single step as that of `C_SpellBook.FindBaseSpellByID` (clean room answer 279).
pub fn base_for_spec(sim: &SimState, spec_id: u32, spell_id: u32) -> u32 {
    let supplied = sim.base_spell_relationships.resolve(spec_id, spell_id);
    if supplied != spell_id || player_spec_id(sim) != Some(spec_id) {
        return supplied;
    }
    super::spell_overrides::overridden_spell(sim, spell_id).unwrap_or(spell_id)
}

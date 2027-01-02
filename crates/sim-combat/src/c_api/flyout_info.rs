//! What the flyout queries read: the flyouts of the host, else those of the class tables. See
//! `docs/specs/spell-book-flyouts.md`.

use crate::c_api::spell_overrides::replacement;
use crate::lua_api::SimState;
use crate::lua_api::globals::spellbook_data::{flyouts, player_knows_spell, spell_metadata};
use crate::lua_api::state::{SpellFlyoutInfo, SpellFlyoutSlot};

/// The flyout of the host, or the row of the table with what the player knows.
pub(crate) fn flyout_info(sim: &SimState, id: u32) -> Option<SpellFlyoutInfo> {
    let supplied = sim.spell_flyouts.get(&id).cloned();
    supplied.or_else(|| Some(table_info(sim, flyouts::flyout(id)?)))
}

fn table_info(sim: &SimState, flyout: &flyouts::Flyout) -> SpellFlyoutInfo {
    let is_of_player = flyouts::is_of_player(sim, flyout);
    let slots: Vec<_> = (flyout.spells.iter())
        .map(|&spell_id| SpellFlyoutSlot {
            spell_id,
            override_spell_id: replacement(sim, spell_id),
            is_known: is_of_player && player_knows_spell(sim, spell_id),
            spell_name: spell_metadata(spell_id).map(|(name, ..)| name.to_string()),
            spec_id: None,
        })
        .collect();
    SpellFlyoutInfo {
        name: flyout.name.to_string(),
        description: flyout.description.to_string(),
        is_known: slots.iter().any(|slot| slot.is_known),
        texture_id: Some(flyout.icon_id),
        slots,
    }
}

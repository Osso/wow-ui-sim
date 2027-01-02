use crate::lua_api::globals::spellbook_data::player_knows_spell;
use crate::lua_api::state::SimState;
use crate::specializations::{self, SpecInfo};
use sim_data_profile::item_set_table::{SetBonus, item_set};
use sim_data_profile::spell_table::SpellFlag;
use std::collections::HashMap;

/// An aura of the player. INFERRED: the server sends each passive spell that the player has as an aura, also the
/// hidden ones of the class and of the specialization. Lua does not show them.
/// A buff of the player, a passive spell that the player has, or a bonus of the sets that he wears.
pub fn has_aura(sim: &SimState, id: u32) -> bool {
    let mut buffs = sim.player.buffs.iter();
    buffs.any(|aura| aura.spell_id as u32 == id)
        || crate::spell_lookup::has_flag(id, SpellFlag::Passive)
            && (player_knows_spell(sim, id)
                || is_of_class(sim, id)
                || is_of_specialization(sim, id))
        || has_set_bonus(sim, id)
}

/// Whether the worn pieces of a set give the spell. Each worn item of the set counts.
fn has_set_bonus(sim: &SimState, id: u32) -> bool {
    let mut pieces: HashMap<u32, u16> = HashMap::new();
    for item in sim.player.equipped_items.values() {
        *pieces
            .entry(crate::items::item_set(item.item_id))
            .or_default() += 1;
    }
    let specialization = active_specialization(sim).map(|spec| spec.id);
    pieces.into_iter().any(|(set, worn)| {
        item_set(set).is_some_and(|set| {
            let gives = |bonus: &SetBonus| {
                bonus.spell == id
                    && bonus.pieces <= worn
                    && (bonus.specialization == 0
                        || Some(bonus.specialization.into()) == specialization)
            };
            !set.is_legacy && set.bonuses.iter().any(gives)
        })
    })
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-mists"))]
fn is_of_class(sim: &SimState, id: u32) -> bool {
    use sim_data_profile::passive_auras::CLASS_PASSIVES;
    let class = sim.player.class_index as u32;
    CLASS_PASSIVES.binary_search(&(class, id)).is_ok()
}

/// No text of the other clients names such a spell.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-mists")))]
fn is_of_class(_sim: &SimState, _id: u32) -> bool {
    false
}

fn is_of_specialization(sim: &SimState, id: u32) -> bool {
    active_specialization(sim).is_some_and(|spec| specialization_has(spec.id, id))
}

#[cfg(feature = "retail-12-1-5")]
fn specialization_has(specialization: u32, id: u32) -> bool {
    let mut spells = crate::spec_display_spells::spells_for_spec(specialization);
    spells.any(|spell| spell.spell_id == id)
}

#[cfg(feature = "client-mists")]
fn specialization_has(specialization: u32, id: u32) -> bool {
    use sim_data_profile::passive_auras::SPECIALIZATION_PASSIVES;
    SPECIALIZATION_PASSIVES
        .binary_search(&(specialization, id))
        .is_ok()
}

/// The other clients have no `SpecializationSpells`.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-mists")))]
fn specialization_has(_specialization: u32, _id: u32) -> bool {
    false
}

pub fn active_specialization(sim: &SimState) -> Option<&'static SpecInfo> {
    let place = usize::try_from(sim.player.active_spec_index - 1).ok()?;
    specializations::specs_for_class(sim.player.class_index as u32).nth(place)
}

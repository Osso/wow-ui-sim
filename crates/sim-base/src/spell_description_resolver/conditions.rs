use crate::lua_api::globals::spellbook_data::player_knows_spell;
use crate::lua_api::state::SimState;
use crate::specializations::{self, SpecInfo};
use sim_data_profile::spell_table::SpellFlag;

/// An aura of the player. INFERRED: the server sends each passive spell that the player has as an aura, also the
/// hidden ones of the class and of the specialization. Lua does not show them.
/// A buff of the player, or a passive spell that the player has.
pub fn has_aura(sim: &SimState, id: u32) -> bool {
    let mut buffs = sim.player.buffs.iter();
    buffs.any(|aura| aura.spell_id as u32 == id)
        || crate::spell_lookup::has_flag(id, SpellFlag::Passive)
            && (player_knows_spell(sim, id)
                || is_of_class(sim, id)
                || is_of_specialization(sim, id))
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

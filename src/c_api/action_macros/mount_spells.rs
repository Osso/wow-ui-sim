//! The known spell names that no spellbook holds: the spells of the collected mounts of this
//! character (clean room answer 248). The macro name lookup reads them, and on the clients with
//! a mount collection also the known-spell test. No mount is a book row.

use crate::lua_api::SimState;
use crate::lua_api::globals::spellbook_data::spell_metadata;

/// The collected mount spell of `Name` or `Name()`, in any case. A mount spell has no subtext.
pub(crate) fn find_mount_spell(sim: &SimState, text: &str) -> Option<u32> {
    let name = text.strip_suffix("()").unwrap_or(text).to_lowercase();
    collected_mount_spells(sim).find(|&spell| {
        spell_metadata(spell).is_some_and(|(own_name, _, _)| own_name.to_lowercase() == name)
    })
}

/// INFERRED: the client knows the spell of each collected mount.
#[cfg(collections_api)]
pub(crate) fn is_collected_mount_spell(sim: &SimState, spell_id: u32) -> bool {
    collected_mount_spells(sim).any(|spell| spell == spell_id)
}

/// Read from the mount journal state. Its mounts have no faction, so none is left out for it.
fn collected_mount_spells(sim: &SimState) -> impl Iterator<Item = u32> {
    let mounts = sim.world.mounts.iter();
    mounts
        .filter(|mount| mount.is_collected && client_has_mount(sim, mount.mount_id))
        .map(|mount| mount.spell_id)
}

/// Wrath has the mounts of its companion list only.
#[cfg(feature = "client-wrath")]
fn client_has_mount(sim: &SimState, mount_id: u32) -> bool {
    sim.wrath_legacy
        .eligible_mounts
        .contains(&(mount_id as i32))
}

#[cfg(not(feature = "client-wrath"))]
fn client_has_mount(_sim: &SimState, _mount_id: u32) -> bool {
    true
}

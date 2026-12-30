//! The spells of the collected mounts of this character. The clients with a mount collection know
//! them (clean room answers 248 and 303): `known_player_spells` reads them. The name lookup of
//! the other clients asks for them here. No mount is a book row.

use crate::lua_api::SimState;
#[cfg(not(collections_api))]
use crate::lua_api::globals::spellbook_data::spell_metadata;
use crate::lua_api::state_types::MountData;

/// The collected mount spell of `Name` or `Name()`, in any case. A mount spell has no subtext.
#[cfg(not(collections_api))]
pub(crate) fn find_mount_spell(sim: &SimState, text: &str) -> Option<u32> {
    let name = text.strip_suffix("()").unwrap_or(text).to_lowercase();
    collected_mount_spells(sim).find(|&spell| {
        spell_metadata(spell).is_some_and(|(own_name, _, _)| own_name.to_lowercase() == name)
    })
}

/// INFERRED: a client with a mount collection knows the spell of each collected mount.
pub(crate) fn known_mount_spells(sim: &SimState) -> impl Iterator<Item = u32> {
    let collected = cfg!(collections_api).then(|| collected_mount_spells(sim));
    collected.into_iter().flatten()
}

/// INFERRED: a collected mount is usable on every client, also where it is not a known spell.
pub(crate) fn is_collected_mount_spell(sim: &SimState, spell_id: u32) -> bool {
    collected_mount_spells(sim).any(|spell| spell == spell_id)
}

/// Whether the spell summons a mount, collected or not.
pub(crate) fn is_mount_spell(sim: &SimState, spell_id: u32) -> bool {
    let mut mounts = sim.world.mounts.iter();
    mounts.any(|mount| mount.spell_id == spell_id)
}

/// Read from the mount journal state. Its mounts have no faction, so none is left out for it.
pub(crate) fn collected_mounts(sim: &SimState) -> impl Iterator<Item = &MountData> {
    let mounts = sim.world.mounts.iter();
    mounts.filter(|mount| mount.is_collected && client_has_mount(sim, mount.mount_id))
}

fn collected_mount_spells(sim: &SimState) -> impl Iterator<Item = u32> {
    collected_mounts(sim).map(|mount| mount.spell_id)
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

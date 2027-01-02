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
pub fn is_collected_mount_spell(sim: &SimState, spell_id: u32) -> bool {
    collected_mount_spells(sim).any(|spell| spell == spell_id)
}

/// Whether the spell summons a mount, collected or not.
pub(crate) fn is_mount_spell(sim: &SimState, spell_id: u32) -> bool {
    let mut mounts = sim.world.mounts.iter();
    mounts.any(|mount| mount.spell_id == spell_id)
}

/// The mounts with the flag 0x100 of their `Mount` row: the chargers of the paladin and Soar.
/// Source: Retail 12.1.5.70575 and PTR 12.1.7.70493, the same rows; Forever has none.
const BOOK_MOUNT_SPELLS: &[u32] = &[
    205656, 221883, 221885, 221886, 221887, 254471, 254472, 254473, 254474, 276111, 276112, 363608,
    430747, 430833,
];

/// The mounts with the flag 0x200 and without 0x100. Source: as above.
const PUSHED_MOUNT_SPELLS: &[u32] = &[
    200175, 360954, 368893, 368896, 368899, 368901, 371571, 412088, 413409, 417548, 417552, 417554,
    417556, 425338, 431049, 431050, 439138, 446052, 466133, 1224048,
];

/// Whether the client puts the newly learned mount on the action bar (VERIFIED, clean-room 717).
/// INFERRED: a mount with the flag 0x100 is no companion mount and is left out.
pub(crate) fn is_pushed_mount(spell_id: u32) -> bool {
    cfg!(feature = "retail-12-1-5") && PUSHED_MOUNT_SPELLS.binary_search(&spell_id).is_ok()
}

/// Whether the mount has an item in the spell book (VERIFIED, clean-room 300). The same flag takes
/// it out of the companions (VERIFIED, clean-room 717).
pub(crate) fn is_book_mount(spell_id: u32) -> bool {
    cfg!(feature = "retail-12-1-5") && BOOK_MOUNT_SPELLS.binary_search(&spell_id).is_ok()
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

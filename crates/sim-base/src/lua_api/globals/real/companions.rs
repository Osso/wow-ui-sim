//! The functions of the companion lists. The first five are VERIFIED on Retail and Mists (clean room answer 315,
//! D and E), INFERRED on the other clients. See `docs/specs/companion-functions.md`.
use crate::c_api::action_macros::{collected_mounts, is_book_mount, is_mount_spell};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::state::SimState;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// The known mount spells of the companions, each one time, by name. VERIFIED (315, D): the client sorts by the name
/// of the creature. INFERRED: that name is the name of the mount, and its case does not count.
pub fn mount_spells(sim: &SimState) -> Vec<u32> {
    let mut mounts: Vec<_> = collected_mounts(sim)
        .filter(|mount| !is_book_mount(mount.spell_id))
        .collect();
    mounts.sort_by_cached_key(|mount| mount.name.to_lowercase());
    let mut spells = Vec::with_capacity(mounts.len());
    for mount in mounts {
        if !spells.contains(&mount.spell_id) {
            spells.push(mount.spell_id);
        }
    }
    spells
}

/// What the cursor and an action tell about the spell of a companion: the type, and the index in
/// its list or 0. On Wrath they tell the spell (UNKNOWN).
pub fn companion_of_spell(sim: &SimState, spell_id: u32) -> Option<(&'static str, usize)> {
    let is_companion = is_mount_spell(sim, spell_id) && !is_book_mount(spell_id);
    if cfg!(feature = "client-wrath") || !is_companion {
        return None;
    }
    let position = mount_spells(sim)
        .iter()
        .position(|&spell| spell == spell_id);
    Some(("MOUNT", position.map_or(0, |index| index + 1)))
}

/// VERIFIED (315, D): the three events. `COMPANION_UPDATE` without a type is a changed list, with a
/// type a changed companion (notes of patch 3.0.2). INFERRED: the order.
pub fn publish_list_change(state: &mut LuaState, learned: bool) -> LuaResult<()> {
    let event = if learned {
        "COMPANION_LEARNED"
    } else {
        "COMPANION_UNLEARNED"
    };
    dispatch_event_now(state, event, &[])?;
    dispatch_event_now(state, "COMPANION_UPDATE", &[])
}

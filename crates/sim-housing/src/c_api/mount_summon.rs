use crate::lua_api::globals::real::shapeshift::{AuraChanges, publish_auras};
use crate::lua_api::globals::state_backed_queries::{
    dispatch_event_now, dispatch_named_game_error,
};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::SimState;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::c_api::mount_summon::RANDOM_FAVORITE_MOUNT;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::c_api::mount_summon::RANDOM_FAVORITE_SPELL;
pub(crate) use sim_base::c_api::mount_summon::set_player_mount;

pub fn usable_favorites(sim: &SimState) -> Vec<u32> {
    let mounts = sim.world.mounts.iter().map(|mount| mount.mount_id);
    mounts
        .filter(|id| sim.world.favorite_mounts.contains(id))
        .filter(|id| journal_refusal(sim, *id).is_none())
        .collect()
}

pub fn report_no_favorite(state: &mut LuaState) -> LuaResult<()> {
    let has_mounts = !borrow_state(state)?.world.mounts.is_empty();
    if has_mounts {
        dispatch_named_game_error(
            state,
            "LE_GAME_ERR_MOUNT_NO_FAVORITES",
            "ERR_MOUNT_NO_FAVORITES",
        )
    } else {
        report_no_mount(state)
    }
}

/// The Era and Anniversary tables have the number of this error but no text. INFERRED: without a
/// text the client shows nothing.
pub fn report_no_mount(state: &mut LuaState) -> LuaResult<()> {
    if cfg!(vanilla_client_api) {
        return Ok(());
    }
    dispatch_named_game_error(state, "LE_GAME_ERR_MOUNT_NO_MOUNTS", "ERR_MOUNT_NO_MOUNTS")
}

/// The global string of the first check of the journal that fails. VERIFIED on Retail and Mists
/// (clean room answer 307, B): the order. The spec lists the checks without state here.
pub fn journal_refusal(sim: &SimState, mount_id: u32) -> Option<&'static str> {
    let mut mounts = sim.world.mounts.iter();
    let mount = mounts.find(|mount| mount.mount_id == mount_id)?;
    if !mount.is_collected {
        Some("MOUNT_JOURNAL_NOT_COLLECTED")
    } else if !mount.is_usable {
        Some("MOUNT_JOURNAL_CANT_USE")
    } else if sim.player.in_combat {
        Some("SPELL_FAILED_AFFECTING_COMBAT")
    } else {
        None
    }
}

/// VERIFIED on Mists, INFERRED on the others: the text goes out with `UI_ERROR_MESSAGE`. INFERRED:
/// it has the number of the spell errors.
pub fn report_refusal(state: &mut LuaState, text_global: &str) -> LuaResult<()> {
    dispatch_named_game_error(state, "LE_GAME_ERR_SPELL_FAILED_S", text_global)
}

/// The host mounts the player without a mount of the journal, or ends the active mount.
pub fn supply_mounted(state: &mut LuaState, mounted: bool) -> LuaResult<()> {
    if !mounted {
        return set_player_mount(state, None);
    }
    let was_mounted =
        std::mem::replace(&mut borrow_state_mut(state)?.player.movement.mounted, true);
    if was_mounted {
        return Ok(());
    }
    dispatch_event_now(state, "PLAYER_MOUNT_DISPLAY_CHANGED", &[])
}

/// VERIFIED on Retail and Mists (clean room answer 307, D): the client collects the aura changes
/// and sends `UNIT_AURA` from the update of the frame.
pub fn publish_mount_aura(state: &mut LuaState) -> LuaResult<()> {
    let changed = std::mem::take(&mut borrow_state_mut(state)?.mount_aura_changed);
    if changed {
        let changes = AuraChanges {
            removed: Vec::new(),
            added: true,
        };
        publish_auras(state, &changes)?;
    }
    Ok(())
}

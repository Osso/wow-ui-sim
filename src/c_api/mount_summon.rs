//! The mount of the player: its summon, its aura and its end. See
//! `docs/specs/mount-journal-lifecycle.md`.

use crate::c_api::spell_tooltip::AuraTooltipInput;
use crate::lua_api::globals::combat_verbs::execute_spell_on_optional_unit;
use crate::lua_api::globals::real::math_extensions::random_index;
use crate::lua_api::globals::real::shapeshift::{AuraChanges, publish_auras};
use crate::lua_api::globals::state_backed_queries::{
    dispatch_event_now, dispatch_named_game_error,
};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::mount_capabilities::usable_capability;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// The ID of the random favorite on the cursor and in an action. VERIFIED on Retail and Mists
/// (clean room answer 315, A).
pub(crate) const RANDOM_FAVORITE_MOUNT: u32 = 268_435_455;
/// It gives the random favorite its icon and its tooltip.
#[cfg(not(feature = "client-wrath"))]
pub(crate) const RANDOM_FAVORITE_SPELL: u32 = 150_544;

/// `C_MountJournal.SummonByID`, and the mount action of a slot. The ID 0 is a random favorite too.
pub(crate) fn summon_by_id(state: &mut LuaState, mount_id: u32) -> LuaResult<()> {
    if matches!(mount_id, 0 | RANDOM_FAVORITE_MOUNT) {
        summon_random_favorite(state)
    } else {
        summon_mount(state, mount_id)
    }
}

/// VERIFIED on Retail and Mists (clean room answer 307, A): an active mount only ends, and combat
/// comes before the choice. UNKNOWN: how the client prefers a type of mount, so the choice is even.
fn summon_random_favorite(state: &mut LuaState) -> LuaResult<()> {
    if borrow_state(state)?.world.active_mount_id.is_some() {
        return set_player_mount(state, None);
    }
    if borrow_state(state)?.player.in_combat {
        return report_refusal(state, "SPELL_FAILED_AFFECTING_COMBAT");
    }
    let candidates = usable_favorites(&*borrow_state(state)?);
    let choice = random_index(state, candidates.len())?.and_then(|index| candidates.get(index));
    match choice {
        Some(mount_id) => summon_mount(state, *mount_id),
        None => report_no_favorite(state),
    }
}

fn usable_favorites(sim: &SimState) -> Vec<u32> {
    let mounts = sim.world.mounts.iter().map(|mount| mount.mount_id);
    mounts
        .filter(|id| sim.world.favorite_mounts.contains(id))
        .filter(|id| journal_refusal(sim, *id).is_none())
        .collect()
}

fn report_no_favorite(state: &mut LuaState) -> LuaResult<()> {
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
fn report_no_mount(state: &mut LuaState) -> LuaResult<()> {
    if cfg!(vanilla_client_api) {
        return Ok(());
    }
    dispatch_named_game_error(state, "LE_GAME_ERR_MOUNT_NO_MOUNTS", "ERR_MOUNT_NO_MOUNTS")
}

/// VERIFIED on Retail and Mists (clean room answer 307, A): an active mount ends first, also if
/// the check then refuses the new one.
fn summon_mount(state: &mut LuaState, mount_id: u32) -> LuaResult<()> {
    let spell_id = spell_of_mount(&*borrow_state(state)?, mount_id);
    let Some(spell_id) = spell_id else {
        return report_no_mount(state);
    };
    let active = borrow_state(state)?.world.active_mount_id;
    if active.is_some() {
        set_player_mount(state, None)?;
    }
    if active == Some(mount_id) {
        return Ok(());
    }
    let refusal = journal_refusal(&*borrow_state(state)?, mount_id);
    match refusal {
        Some(text) => report_refusal(state, text),
        None => execute_spell_on_optional_unit(state, spell_id, None),
    }
}

/// The global string of the first check of the journal that fails. VERIFIED on Retail and Mists
/// (clean room answer 307, B): the order. The spec lists the checks without state here.
fn journal_refusal(sim: &SimState, mount_id: u32) -> Option<&'static str> {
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
fn report_refusal(state: &mut LuaState, text_global: &str) -> LuaResult<()> {
    dispatch_named_game_error(state, "LE_GAME_ERR_SPELL_FAILED_S", text_global)
}

/// The end of a cast of a mount spell. Another spell does nothing.
pub(crate) fn finish_mount_spell(state: &mut LuaState, spell_id: u32) -> LuaResult<()> {
    let mount_id = usable_mount_of_spell(&*borrow_state(state)?, spell_id);
    if mount_id.is_some() {
        set_player_mount(state, mount_id)?;
    }
    Ok(())
}

fn usable_mount_of_spell(sim: &SimState, spell_id: u32) -> Option<u32> {
    let mut mounts = sim.world.mounts.iter();
    mounts
        .find(|mount| mount.spell_id == spell_id && mount.is_collected && mount.is_usable)
        .map(|mount| mount.mount_id)
}

pub(crate) fn mount_id_of_spell(sim: &SimState, spell_id: u32) -> Option<u32> {
    let mut mounts = sim.world.mounts.iter();
    mounts
        .find(|mount| mount.spell_id == spell_id)
        .map(|mount| mount.mount_id)
}

fn spell_of_mount(sim: &SimState, mount_id: u32) -> Option<u32> {
    let mut mounts = sim.world.mounts.iter();
    mounts
        .find(|mount| mount.mount_id == mount_id)
        .map(|mount| mount.spell_id)
}

/// Dismount if this mount is the active one, and tell whether it was. The part for a mount of
/// `cancel_active_spell`.
pub(crate) fn dismiss_if_active(state: &mut LuaState, mount_id: Option<u32>) -> LuaResult<bool> {
    let is_active = mount_id.is_some() && borrow_state(state)?.world.active_mount_id == mount_id;
    if is_active {
        set_player_mount(state, None)?;
    }
    Ok(is_active)
}

/// The host mounts the player without a mount of the journal, or ends the active mount.
pub(crate) fn supply_mounted(state: &mut LuaState, mounted: bool) -> LuaResult<()> {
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

pub(crate) fn dismiss(state: &mut LuaState) -> LuaResult<u32> {
    set_player_mount(state, None)?;
    Ok(0)
}

/// VERIFIED on Retail and Mists (clean room answer 307, D): `PLAYER_MOUNT_DISPLAY_CHANGED` comes
/// after the store, only for a changed value. The order of the two events is a choice of the
/// simulator. `UNIT_AURA` follows at the next frame.
pub(crate) fn set_player_mount(state: &mut LuaState, mount_id: Option<u32>) -> LuaResult<()> {
    let (journal_changed, display_changed) = {
        let mut sim = borrow_state_mut(state)?;
        let journal_changed = sim.world.active_mount_id != mount_id;
        let mounted = mount_id.is_some();
        let display_changed = journal_changed || sim.player.movement.mounted != mounted;
        if journal_changed {
            change_mount_aura(&mut sim, mount_id);
        }
        sim.world.active_mount_id = mount_id;
        sim.player.movement.mounted = mounted;
        (journal_changed, display_changed)
    };
    if journal_changed {
        let companion_type = create_string(state, "MOUNT");
        dispatch_event_now(state, "COMPANION_UPDATE", &[companion_type])?;
    }
    if display_changed {
        dispatch_event_now(state, "PLAYER_MOUNT_DISPLAY_CHANGED", &[])?;
    }
    if journal_changed {
        // INFERRED: the pinned Journal refreshes only equipment for the player
        // display event; its model-scene observer also refreshes the button.
        dispatch_event_now(state, "UI_MODEL_SCENE_INFO_UPDATED", &[])?;
    }
    Ok(())
}

/// Replace the aura of the active mount with that of the new one.
fn change_mount_aura(sim: &mut SimState, mount_id: Option<u32>) {
    let old = active_mount_spell(sim);
    let new = mount_id.and_then(|id| spell_of_mount(sim, id));
    let (ended, kept) = std::mem::take(&mut sim.player.buffs)
        .into_iter()
        .partition::<Vec<_>, _>(|aura| Some(aura.spell_id as u32) == old);
    sim.player.buffs = kept;
    for aura in &ended {
        sim.aura_tooltip_inputs.remove(&aura.aura_instance_id);
    }
    let aura = new.and_then(|spell| crate::lua_api::game_data::player_aura(sim, spell));
    sim.mount_aura_changed |= aura.is_some() || !ended.is_empty();
    if let Some(aura) = aura {
        supply_capability(sim, mount_id, aura.aura_instance_id);
        sim.player.buffs.push(aura);
    }
}

/// The amount of effect 1 of a mount aura is the capability that the summon chose (clean room answer 498).
fn supply_capability(sim: &mut SimState, mount_id: Option<u32>, aura_instance_id: i32) {
    let mut mounts = sim.world.mounts.iter();
    let mount = mounts.find(|mount| Some(mount.mount_id) == mount_id);
    let capability = mount.and_then(|mount| usable_capability(sim, mount.mount_type));
    if let Some(capability) = capability {
        let input = AuraTooltipInput {
            points: Some(vec![f64::from(capability)]),
            ..Default::default()
        };
        sim.aura_tooltip_inputs.insert(aura_instance_id, input);
    }
}

fn active_mount_spell(sim: &SimState) -> Option<u32> {
    let mount_id = sim.world.active_mount_id?;
    spell_of_mount(sim, mount_id)
}

/// Whether the player has the aura of the active mount. Without it the mount ends.
pub(crate) fn has_mount_aura(sim: &SimState) -> bool {
    let mut auras = sim.player.buffs.iter();
    active_mount_spell(sim).is_some_and(|spell| auras.any(|aura| aura.spell_id as u32 == spell))
}

/// VERIFIED on Retail and Mists (clean room answer 307, D): the client collects the aura changes
/// and sends `UNIT_AURA` from the update of the frame.
pub(crate) fn publish_mount_aura(state: &mut LuaState) -> LuaResult<()> {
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

#[cfg(all(
    test,
    any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-mists"
    )
))]
mod tests;

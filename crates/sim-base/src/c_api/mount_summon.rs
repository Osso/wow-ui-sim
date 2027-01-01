//! The mount of the player: its summon, its aura and its end. See
//! `docs/specs/mount-journal-lifecycle.md`.

use crate::c_api::spell_tooltip::AuraTooltipInput;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::mount_capabilities::usable_capability;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// The ID of the random favorite on the cursor and in an action. VERIFIED on Retail and Mists
/// (clean room answer 315, A).
pub const RANDOM_FAVORITE_MOUNT: u32 = 268_435_455;
/// It gives the random favorite its icon and its tooltip.
pub const RANDOM_FAVORITE_SPELL: u32 = 150_544;

/// The end of a cast of a mount spell. Another spell does nothing.
pub fn finish_mount_spell(state: &mut LuaState, spell_id: u32) -> LuaResult<()> {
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

pub fn spell_of_mount(sim: &SimState, mount_id: u32) -> Option<u32> {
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

pub fn dismiss(state: &mut LuaState) -> LuaResult<u32> {
    set_player_mount(state, None)?;
    Ok(0)
}

/// VERIFIED on Retail and Mists (clean room answer 307, D): `PLAYER_MOUNT_DISPLAY_CHANGED` comes
/// after the store, only for a changed value. The order of the two events is a choice of the
/// simulator. `UNIT_AURA` follows at the next frame.
pub fn set_player_mount(state: &mut LuaState, mount_id: Option<u32>) -> LuaResult<()> {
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
pub fn change_mount_aura(sim: &mut SimState, mount_id: Option<u32>) {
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

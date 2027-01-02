//! Rilua A_Admin handlers — Transmog & collections.
//!
//! Extracted from rilua_admin_extras.rs per the 750-line file cap and to keep
//! each sub-module focused on a single concern. The parent entry
//! point in admin.rs imports these as pub(super) and weaves
//! them into the A_Admin TableBuilder chain.

use super::real::companions::{mount_spells, publish_list_change};
use super::state_backed_queries::dispatch_event_now;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::event::{Event, EventArg};
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::ToyData;
use crate::lua_api::state_defaults::toy_data;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_base::lua_api::globals::admin::{change_and_compare_bars, publish_placement};
use sim_base::spell_auto_place;
use std::collections::HashSet;

// ── Transmog & collections ────────────────────────────────────────────────────

const DEFAULT_TRANSMOG_SOURCE_TYPE: i32 = 1;

pub fn add_transmog(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    sim.world.collected_transmogs.insert(id);
    set_source_collected(&mut sim, id, true);
    Ok(0)
}

pub fn remove_transmog(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    sim.world.collected_transmogs.remove(&id);
    set_source_collected(&mut sim, id, false);
    Ok(0)
}

fn set_source_collected(sim: &mut crate::lua_api::SimState, id: i32, collected: bool) {
    let rows = sim.world.transmog_appearances.iter_mut();
    for row in rows.filter(|row| row.source_id == id) {
        row.is_collected = collected;
    }
    #[cfg(not(feature = "client-wrath"))]
    if let Some(source) = sim.transmog_appearance_sources.get_mut(&i64::from(id)) {
        source.is_collected = collected;
    }
}

pub fn add_transmog_appearance(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::state_types::TransmogAppearance;
    let source_id = i32::from_stack(state, 1)?;
    let category_id = i32::from_stack(state, 2)?;
    let item_id = i32::from_stack(state, 3)?;
    let mut st = borrow_state_mut(state)?;
    let visual_id = st
        .world
        .transmog_appearances
        .iter()
        .map(|a| a.visual_id)
        .max()
        .unwrap_or(0)
        + 1;
    st.world.transmog_appearances.push(TransmogAppearance {
        source_id,
        visual_id,
        category_id,
        item_id,
        is_collected: true,
        source_type: DEFAULT_TRANSMOG_SOURCE_TYPE,
        item_mod_id: 0,
        inventory_type: None,
    });
    st.latest_transmog_appearance = Some((visual_id, category_id));
    st.record_collected_set_source(source_id);
    Ok(0)
}

pub fn set_transmog_for_slot(state: &mut LuaState) -> LuaResult<u32> {
    let slot_id = i32::from_stack(state, 1)?;
    let source_id = i32::from_stack(state, 2)?;
    borrow_state_mut(state)?
        .world
        .applied_transmog_slots
        .insert(slot_id, source_id);
    Ok(0)
}

pub fn collect_heirloom(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .world
        .collected_heirlooms
        .insert(item_id as u32);
    Ok(0)
}

pub fn uncollect_heirloom(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .world
        .collected_heirlooms
        .remove(&(item_id as u32));
    Ok(0)
}

pub fn set_mount_collected(state: &mut LuaState) -> LuaResult<u32> {
    let mount_id = i32::from_stack(state, 1)? as u32;
    let collected = bool::from_stack(state, 2)?;
    update_mount_collection(state, mount_id, collected)
}

pub fn set_pet_collected(state: &mut LuaState) -> LuaResult<u32> {
    let species_id = i32::from_stack(state, 1)? as u32;
    let collected = bool::from_stack(state, 2)?;
    update_pet_collection(state, species_id, collected)
}

pub fn set_toy_collected(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = i32::from_stack(state, 1)? as u32;
    let collected = bool::from_stack(state, 2)?;
    update_toy_collection(state, item_id, collected)
}

pub fn set_campsite_collected(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)? as u32;
    let collected = bool::from_stack(state, 2)?;
    let mut st = borrow_state_mut(state)?;
    let mut newly_collected = false;
    if let Some(scene) = st
        .world
        .warband_scenes
        .iter_mut()
        .find(|scene| scene.warband_scene_id == id)
    {
        newly_collected = collected && !scene.is_collected;
        scene.is_collected = collected;
        if !collected {
            scene.is_favorite = false;
        }
    }

    if newly_collected {
        st.events.push(Event {
            name: "NEW_WARBAND_SCENE_ADDED".to_string(),
            args: vec![EventArg::Number(id as f64)],
        });
    }

    Ok(0)
}

pub fn collect_campsite(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)? as u32;
    let mut st = borrow_state_mut(state)?;
    let mut newly_collected = false;
    if let Some(scene) = st
        .world
        .warband_scenes
        .iter_mut()
        .find(|scene| scene.warband_scene_id == id)
    {
        newly_collected = !scene.is_collected;
        scene.is_collected = true;
    }

    if newly_collected {
        st.events.push(Event {
            name: "NEW_WARBAND_SCENE_ADDED".to_string(),
            args: vec![EventArg::Number(id as f64)],
        });
    }

    Ok(0)
}

pub fn uncollect_campsite(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)? as u32;
    let mut st = borrow_state_mut(state)?;
    if let Some(scene) = st
        .world
        .warband_scenes
        .iter_mut()
        .find(|scene| scene.warband_scene_id == id)
    {
        scene.is_collected = false;
        scene.is_favorite = false;
    }
    Ok(0)
}

pub fn set_summoned_battle_pet_guid(state: &mut LuaState) -> LuaResult<u32> {
    let pet_guid = Option::<String>::from_stack(state, 1)?;
    borrow_state_mut(state)?.pet.summoned_battle_pet_guid = pet_guid;
    Ok(0)
}

pub fn set_can_show_achievement_ui(state: &mut LuaState) -> LuaResult<u32> {
    let available = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.can_show_achievement_ui = available;
    Ok(0)
}

pub fn set_achievement_earned(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    if !bool::from_stack(state, 2)? {
        let mut st = borrow_state_mut(state)?;
        st.world.earned_achievements.remove(&id);
        st.world.achievement_completion_dates.remove(&id);
        return Ok(0);
    }
    let newly_earned = record_achievement_earned(&mut *borrow_state_mut(state)?, id);
    // VERIFIED (R88h268): the Camelot Legacy page refreshes on this event and
    // reselects only an already-selected row. INFERRED: this supplied earn
    // sends it; native emission and equal-write policy stay UNKNOWN.
    if ACTIVE == ClientProfile::WowForever {
        publish_achievement_earned(state, id, !newly_earned)?;
    }
    Ok(0)
}

/// `AchievementInfoDocumentation.lua` declares `achievementID, alreadyEarned`.
/// The Wrath handlers read only the ID.
fn publish_achievement_earned(
    state: &mut LuaState,
    achievement_id: i32,
    already_earned: bool,
) -> LuaResult<()> {
    let payload = [
        Val::Num(f64::from(achievement_id)),
        Val::Bool(already_earned),
    ];
    let documented = if ACTIVE == ClientProfile::Wrath { 1 } else { 2 };
    dispatch_event_now(state, "ACHIEVEMENT_EARNED", &payload[..documented])
}

pub fn has_achievement(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let result = is_achievement_earned(&borrow_state(state)?.world.earned_achievements, id);
    state.push(Val::Bool(result));
    Ok(1)
}

fn is_achievement_earned(earned_achievements: &HashSet<i32>, id: i32) -> bool {
    earned_achievements.contains(&id)
}

pub fn earn_achievement(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let newly_earned = {
        let mut sim = borrow_state_mut(state)?;
        record_achievement_earned(&mut sim, id)
    };
    if newly_earned {
        publish_achievement_earned(state, id, false)?;
    }
    Ok(0)
}

fn record_achievement_earned(sim: &mut crate::lua_api::state::SimState, id: i32) -> bool {
    let newly_earned = sim.world.earned_achievements.insert(id);
    if newly_earned {
        sim.world
            .achievement_completion_dates
            .insert(id, sim.calendar_now);
    }
    newly_earned
}

pub fn collect_mount(state: &mut LuaState) -> LuaResult<u32> {
    update_mount_collection(state, u32::from_stack(state, 1)?, true)
}

pub fn uncollect_mount(state: &mut LuaState) -> LuaResult<u32> {
    update_mount_collection(state, u32::from_stack(state, 1)?, false)
}

fn update_mount_collection(state: &mut LuaState, mount_id: u32, collected: bool) -> LuaResult<u32> {
    let before = mount_spells(&*borrow_state(state)?).len();
    let (changed, bars) = change_and_compare_bars(state, |sim| {
        let (spell, is_new) = write_mount_collection(sim, mount_id, collected)?;
        let placed = is_new.then(|| spell_auto_place::place(sim, spell));
        Some((spell, placed.unwrap_or_default()))
    })?;
    let (spell, placed) = changed.ok_or_else(|| {
        runtime_error(format!(
            "A_Admin: mount {mount_id} is not in the mount journal"
        ))
    })?;
    let after = mount_spells(&*borrow_state(state)?).len();
    if after != before {
        publish_list_change(state, after > before)?;
    }
    // INFERRED order: after the event of the list.
    publish_placement(state, spell, &bars, &placed)?;
    publish_mount_usability_changed(state)?;
    Ok(0)
}

/// Returns the spell of the mount and whether the mount is new. `None`: no such mount.
fn write_mount_collection(
    sim: &mut SimState,
    mount_id: u32,
    collected: bool,
) -> Option<(u32, bool)> {
    let mut mounts = sim.world.mounts.iter_mut();
    let mount = mounts.find(|mount| mount.mount_id == mount_id)?;
    let is_new = collected && !mount.is_collected;
    mount.is_collected = collected;
    mount.is_usable = collected;
    let spell = mount.spell_id;
    sim.usability_watch.mark_dirty();
    Some((spell, is_new))
}

fn publish_mount_usability_changed(state: &mut LuaState) -> LuaResult<()> {
    // VERIFIED (R88h268): this no-payload event rebuilds the open journal;
    // the journal does not register NEW_MOUNT_ADDED for this refresh.
    // INFERRED: this supplied write sends it; which event a native ownership
    // transition emits, its order, and equal-write policy stay UNKNOWN.
    if ACTIVE == ClientProfile::WowForever {
        dispatch_event_now(state, "MOUNT_JOURNAL_USABILITY_CHANGED", &[])?;
    }
    Ok(())
}

pub fn collect_pet(state: &mut LuaState) -> LuaResult<u32> {
    update_pet_collection(state, u32::from_stack(state, 1)?, true)
}

pub fn uncollect_pet(state: &mut LuaState) -> LuaResult<u32> {
    update_pet_collection(state, u32::from_stack(state, 1)?, false)
}

fn update_pet_collection(state: &mut LuaState, species_id: u32, collected: bool) -> LuaResult<u32> {
    {
        let mut st = borrow_state_mut(state)?;
        #[cfg(feature = "retail-12-1-5")]
        if collected {
            crate::c_api::c_pet_journal::mutations::recollect_released_catalog_pet(
                &mut st, species_id,
            );
        }
        let mut pets = st.world.pets.iter_mut();
        let pet = pets
            .find(|pet| pet.species_id == species_id)
            .ok_or_else(|| {
                runtime_error(format!(
                    "A_Admin: pet species {species_id} is not in the pet journal"
                ))
            })?;
        pet.is_collected = collected;
    }
    publish_pet_list_update(state)?;
    Ok(0)
}

fn publish_pet_list_update(state: &mut LuaState) -> LuaResult<()> {
    // VERIFIED (R88h268): this no-payload event refreshes the list and the
    // current card. INFERRED: this supplied write sends it; whether native
    // collection emits it, COMPANION_UPDATE, or both stays UNKNOWN.
    if ACTIVE == ClientProfile::WowForever {
        dispatch_event_now(state, "PET_JOURNAL_LIST_UPDATE", &[])?;
    }
    Ok(())
}

pub fn collect_toy(state: &mut LuaState) -> LuaResult<u32> {
    update_toy_collection(state, u32::from_stack(state, 1)?, true)
}

pub fn uncollect_toy(state: &mut LuaState) -> LuaResult<u32> {
    update_toy_collection(state, u32::from_stack(state, 1)?, false)
}

/// The toy row of the item. The simulator has no list of the toys of a client, so the call makes a row
/// for an item without one.
fn toy_row(sim: &mut SimState, item_id: u32) -> LuaResult<&mut ToyData> {
    let toys = &sim.world.toys;
    let index = match toys.iter().position(|toy| toy.item_id == item_id) {
        Some(index) => index,
        None => {
            let item = sim.item_info(item_id).ok_or_else(|| {
                runtime_error(format!("A_Admin: the client has no item {item_id}"))
            })?;
            sim.world.toys.push(toy_data(item_id, item, false));
            sim.world.toys.len() - 1
        }
    };
    Ok(&mut sim.world.toys[index])
}

fn update_toy_collection(state: &mut LuaState, item_id: u32, collected: bool) -> LuaResult<u32> {
    let newly_acquired = {
        let mut st = borrow_state_mut(state)?;
        let toy = toy_row(&mut st, item_id)?;
        let newly_acquired = collected && !toy.is_collected;
        toy.is_collected = collected;
        toy.is_usable = collected;
        if newly_acquired {
            st.world.toy_fanfare.mark_acquired(item_id);
        } else if !collected {
            st.world.toy_fanfare.clear(item_id);
        }
        newly_acquired
    };
    publish_toy_updated(state, item_id, newly_acquired)?;
    Ok(0)
}

fn publish_toy_updated(state: &mut LuaState, item_id: u32, newly_acquired: bool) -> LuaResult<()> {
    // VERIFIED (R88h268): TOYS_UPDATED carries (itemID, new, fanfare); one
    // native path takes fanfare from the toy record. INFERRED: this supplied
    // learn uses that tuple; the exact unlearn tuple and equal-write policy
    // stay UNKNOWN.
    if ACTIVE == ClientProfile::WowForever {
        let has_fanfare = borrow_state(state)?
            .world
            .toy_fanfare
            .needs_fanfare(item_id);
        dispatch_event_now(
            state,
            "TOYS_UPDATED",
            &[
                Val::Num(f64::from(item_id)),
                Val::Bool(newly_acquired),
                Val::Bool(has_fanfare),
            ],
        )?;
    }
    Ok(())
}

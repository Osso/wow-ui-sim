//! Last challenge completion snapshot, independent of historical weekly bests.

use crate::c_api::ensure_namespace;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::{item_guid_for_bag_slot, item_id_is_keystone};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, create_table_with_capacity,
    table_set_static,
};
use crate::lua_api::state::{CursorInfo, CursorItemOrigin};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::{BTreeMap, BTreeSet};

mod inferred;

const CHALLENGE_MAP_ITEM_MODIFIER_ID: u32 = 17;
const KEYSTONE_LEVEL_ITEM_MODIFIER_ID: u32 = 18;
const FIRST_KEYSTONE_AFFIX_ITEM_MODIFIER_ID: u32 = 19;
const SECOND_KEYSTONE_AFFIX_ITEM_MODIFIER_ID: u32 = 20;
const LAST_KEYSTONE_AFFIX_ITEM_MODIFIER_ID: u32 = 22;
const UNSPECIFIED_CHALLENGE_MODE_ID: u32 = 0;
const ABSENT_CURRENT_MAP_ID: u32 = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum KeystoneLocation {
    Bag(i32, i32),
    Equipment(i32),
}

#[derive(Debug, Default)]
pub struct KeystoneState {
    pub receptacle_guid: Option<String>,
    /// Selected item instance; `None` represents no selected keystone.
    pub selected_guid: Option<String>,
    /// INFERRED simulator cache for the resolved item behind the selected GUID.
    pub selected_item_id: Option<u32>,
    pub selected_location: Option<KeystoneLocation>,
    pub selected_mode: Option<i32>,
    /// Host-supplied result of the keystone cursor-staging permission gate.
    pub cursor_stage_permission: Option<bool>,
    /// INFERRED (R88z.z1 simulator mapping): empty-default detail lookups for the selected key.
    pub slotted_tooltip_input: Option<crate::c_api::SlottedKeystoneTooltipInput>,
    pub item_modifiers: BTreeMap<KeystoneLocation, (u32, Vec<(u32, u32)>)>,
    pub current_map_selector: Option<u32>,
    pub reason_one_locks: BTreeSet<KeystoneLocation>,
    pub other_locks: BTreeSet<KeystoneLocation>,
    pub native_locks: BTreeSet<KeystoneLocation>,
}

impl KeystoneState {
    pub fn is_locked(&self, location: KeystoneLocation) -> bool {
        self.reason_one_locks.contains(&location)
            || self.other_locks.contains(&location)
            || self.native_locks.contains(&location)
    }
}

/// Host-supplied result of the most recently completed challenge.
#[derive(Debug, Clone, Default)]
pub struct ChallengeCompletionInfo {
    pub map_challenge_mode_id: i32,
    pub level: i32,
    /// Completion time in milliseconds, as consumed by ChallengesUI.
    pub time: f64,
    pub on_time: bool,
    pub keystone_upgrade_levels: i32,
    pub practice_run: bool,
    pub old_overall_dungeon_score: Option<f64>,
    pub new_overall_dungeon_score: Option<f64>,
    pub is_map_record: bool,
    pub is_affix_record: bool,
    pub is_eligible_for_score: bool,
    pub members: Vec<ChallengeCompletionMember>,
}

#[derive(Debug, Clone)]
pub struct ChallengeCompletionMember {
    pub member_guid: String,
    pub name: String,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_ChallengeMode")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetChallengeCompletionInfo",
        get_challenge_completion_info,
    )?;
    if supports_keystone_profile() {
        register_power_level_handler(state, namespace)?;
        table_set_rust_fn_static(state, namespace, "GetOverallDungeonScore", overall_score)?;
    }
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        register_keystone_handlers(state, namespace)?;
    }
    Ok(())
}

fn register_power_level_handler(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "GetPowerLevelDamageHealthMod",
        get_power_level_damage_health_mod,
    )
}

// Forever ChallengeModeInfoDocumentation.lua:11,26,30,211,264,291,314.
fn register_keystone_handlers(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "HasSlottedKeystone", has_slotted_keystone)?;
    table_set_rust_fn_static(state, namespace, "SlotKeystone", slot_keystone)?;
    table_set_rust_fn_static(state, namespace, "RemoveKeystone", remove_keystone)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetSlottedKeystoneInfo",
        get_slotted_keystone_info,
    )?;
    table_set_rust_fn_static(state, namespace, "CloseKeystoneFrame", close_keystone_frame)?;
    table_set_rust_fn_static(state, namespace, "ClearKeystone", clear_keystone)?;
    // Retail ChallengeModeInfoDocumentation.lua:318–325.
    #[cfg(feature = "client-retail")]
    table_set_rust_fn_static(state, namespace, "StartChallengeMode", start_challenge_mode)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "CanUseKeystoneInCurrentMap",
        can_use_keystone_in_current_map,
    )?;
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    let builder = if supports_keystone_profile() {
        builder
            .set_function("SetChallengePowerLevelMods", set_challenge_power_level_mods)?
            .set_function("RecordMythicPlusRun", record_mythic_plus_run)?
    } else {
        builder
    };
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        builder.set_function("SetKeystoneItemInfo", set_keystone_item_info)
    } else {
        Ok(builder)
    }
}

fn supports_keystone_profile() -> bool {
    matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    )
}

// INFERRED: the season rating is the sum of best supplied run scores per map.
// Retail/PTR/Forever ChallengeModeInfoDocumentation.lua:184.
fn overall_score(state: &mut LuaState) -> LuaResult<u32> {
    let score = {
        let sim = borrow_state(state)?;
        let season = sim.mythic_plus.current_season;
        let mut best = BTreeMap::<i32, f64>::new();
        for run in &sim.mythic_plus.run_history {
            if run.season == season && run.run_score.is_finite() && run.run_score > 0.0 {
                let map_best = best.entry(run.map_challenge_mode_id).or_default();
                *map_best = map_best.max(run.run_score);
            }
        }
        best.values().sum()
    };
    state.push(Val::Num(score));
    Ok(1)
}

fn record_mythic_plus_run(state: &mut LuaState) -> LuaResult<u32> {
    let map_challenge_mode_id = i32::from_stack(state, 1)?;
    let level = i32::from_stack(state, 2)?;
    let duration_sec = i32::from_stack(state, 3)?;
    let completed = bool::from_stack(state, 4)?;
    let run_score = f64::from_stack(state, 5)?;
    let this_week = bool::from_stack(state, 6)?;
    if map_challenge_mode_id <= 0
        || level <= 0
        || duration_sec <= 0
        || !run_score.is_finite()
        || run_score < 0.0
    {
        return Err(rilua::runtime_error("invalid Mythic+ run"));
    }
    let mut sim = borrow_state_mut(state)?;
    let season = sim.mythic_plus.current_season;
    sim.mythic_plus
        .run_history
        .push(crate::lua_api::state::MythicPlusRun {
            map_challenge_mode_id,
            level,
            duration_sec,
            completed,
            season,
            run_score,
            this_week,
            #[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
            completion_date: None,
        });
    Ok(0)
}

fn set_challenge_power_level_mods(state: &mut LuaState) -> LuaResult<u32> {
    let level = i32::from_stack(state, 1)?;
    if matches!(stack_val(state, 2), Val::Nil) {
        borrow_state_mut(state)?
            .challenge_run
            .power_level_mods
            .remove(&level);
        return Ok(0);
    }
    let damage = f64::from_stack(state, 2)?;
    let health = f64::from_stack(state, 3)?;
    borrow_state_mut(state)?
        .challenge_run
        .power_level_mods
        .insert(level, (damage, health));
    Ok(0)
}

fn get_power_level_damage_health_mod(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local damageMod, healthMod = C_ChallengeMode.GetPowerLevelDamageHealthMod(powerLevel)";
    if matches!(stack_val(state, 1), Val::Nil) {
        return Err(rilua::runtime_error(USAGE));
    }
    let level = i32::from_stack(state, 1)?;
    let modifiers = {
        let sim = borrow_state(state)?;
        sim.challenge_run.power_level_mods.get(&level).copied()
    };
    let Some((damage, health)) = modifiers else {
        return Ok(0);
    };
    // INFERRED (R88g9 (native evidence pending)): values come only from host input.
    state.push(Val::Num(damage));
    state.push(Val::Num(health));
    Ok(2)
}

fn set_keystone_item_info(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let item_id = u32::from_stack(state, 3)?;
    let map_selector = u32::from_stack(state, 4)?;
    let map_id = u32::from_stack(state, 5)?;
    let level = u32::from_stack(state, 6)?;
    let first_affix = u32::from_stack(state, 7)?;
    let second_affix = u32::from_stack(state, 8)?;
    let modifiers = vec![
        (CHALLENGE_MAP_ITEM_MODIFIER_ID, map_id),
        (KEYSTONE_LEVEL_ITEM_MODIFIER_ID, level),
        (FIRST_KEYSTONE_AFFIX_ITEM_MODIFIER_ID, first_affix),
        (SECOND_KEYSTONE_AFFIX_ITEM_MODIFIER_ID, second_affix),
    ];
    let mut sim = borrow_state_mut(state)?;
    sim.keystone.current_map_selector = Some(map_selector);
    sim.keystone
        .item_modifiers
        .insert(KeystoneLocation::Bag(bag, slot), (item_id, modifiers));
    Ok(0)
}

#[cfg(feature = "client-retail")]
fn start_challenge_mode(state: &mut LuaState) -> LuaResult<u32> {
    let run = run_from_slotted_keystone(state)?;
    let started = run.is_some();
    if let Some(run) = run {
        // INFERRED simulator settlement; R88h154 does not establish consumption.
        super::challenge_run::activate_run(state, run)?;
    }
    state.push(Val::Bool(started));
    Ok(1)
}

#[cfg(feature = "client-retail")]
fn run_from_slotted_keystone(
    state: &LuaState,
) -> LuaResult<Option<super::challenge_run::ActiveRun>> {
    let sim = borrow_state(state)?;
    if sim.challenge_run.active.is_some() || !valid_start_selection(&sim) {
        return Ok(None);
    }
    let Some(modifiers) = read_selected_keystone_modifiers(state)? else {
        return Ok(None);
    };
    Ok(decode_slotted_run(&sim, &modifiers))
}

#[cfg(feature = "client-retail")]
fn valid_start_selection(sim: &crate::lua_api::SimState) -> bool {
    let Some(location @ KeystoneLocation::Bag(..)) = sim.keystone.selected_location else {
        return false;
    };
    let Some(item_id) = sim.keystone.selected_item_id else {
        return false;
    };
    // C_Container pickup removed the bag row before SlotKeystone took the cursor.
    keystone_context_available(sim)
        && sim.keystone.reason_one_locks.contains(&location)
        && keystone_matches_current_map(sim, location, item_id)
}

#[cfg(feature = "client-retail")]
fn decode_slotted_run(
    sim: &crate::lua_api::SimState,
    modifiers: &[(u32, u32)],
) -> Option<super::challenge_run::ActiveRun> {
    let map_id = keystone_modifier_value(modifiers, CHALLENGE_MAP_ITEM_MODIFIER_ID)? as i32;
    let map = sim.challenge_run.maps.get(&map_id)?;
    let level = keystone_modifier_value(modifiers, KEYSTONE_LEVEL_ITEM_MODIFIER_ID)? as i32;
    if level <= 0 {
        return None;
    }
    let affixes = (FIRST_KEYSTONE_AFFIX_ITEM_MODIFIER_ID..=LAST_KEYSTONE_AFFIX_ITEM_MODIFIER_ID)
        .filter_map(|kind| keystone_modifier_value(modifiers, kind))
        .filter(|id| *id != 0)
        .map(|id| id as i32)
        .collect();
    Some(super::challenge_run::ActiveRun {
        map_id,
        event_map_id: map.map_id,
        level,
        affixes,
        charged: false,
        deaths: 0,
        time_lost: 0.0,
    })
}

fn get_slotted_keystone_info(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED (R88g9 (native evidence pending)): read modifier IDs from the selected item.
    let Some(modifiers) = read_selected_keystone_modifiers(state)? else {
        return Ok(0);
    };
    let map_id = keystone_modifier_value(&modifiers, CHALLENGE_MAP_ITEM_MODIFIER_ID).unwrap_or(0);
    let level = keystone_modifier_value(&modifiers, KEYSTONE_LEVEL_ITEM_MODIFIER_ID).unwrap_or(0);
    let affixes = create_table(state);
    state.push(Val::Num(f64::from(map_id)));
    state.push(affixes);
    let mut index = 1_i64;
    for kind in FIRST_KEYSTONE_AFFIX_ITEM_MODIFIER_ID..=LAST_KEYSTONE_AFFIX_ITEM_MODIFIER_ID {
        if let Some(id) = keystone_modifier_value(&modifiers, kind).filter(|id| *id != 0) {
            crate::c_api::helpers::set_table_array(state, affixes, index, Val::Num(f64::from(id)));
            index += 1;
        }
    }
    state.push(Val::Num(f64::from(level)));
    Ok(3)
}

fn read_selected_keystone_modifiers(state: &LuaState) -> LuaResult<Option<Vec<(u32, u32)>>> {
    let sim = borrow_state(state)?;
    let Some(item_id) = sim.keystone.selected_item_id else {
        return Ok(None);
    };
    let Some(location) = sim.keystone.selected_location else {
        return Ok(None);
    };
    if sim.keystone.selected_guid.is_none() {
        return Ok(None);
    }
    let Some((stored_id, modifiers)) = sim.keystone.item_modifiers.get(&location) else {
        return Ok(None);
    };
    Ok((*stored_id == item_id).then(|| modifiers.clone()))
}

fn keystone_modifier_value(modifiers: &[(u32, u32)], kind: u32) -> Option<u32> {
    modifiers
        .iter()
        .find_map(|(modifier_kind, value)| (*modifier_kind == kind).then_some(*value))
}

fn has_slotted_keystone(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED (R88n.4c-q1): GUID presence does not resolve or validate its item object.
    let has_selected_guid = borrow_state(state)?.keystone.selected_guid.is_some();
    state.push(Val::Bool(has_selected_guid));
    Ok(1)
}

fn slot_keystone(state: &mut LuaState) -> LuaResult<u32> {
    let Some((bag, slot, item_id)) = cursor_keystone_item(state)? else {
        return Ok(0);
    };
    if borrow_state(state)?.item_info(item_id).is_none() {
        return Ok(0);
    }
    let location = KeystoneLocation::Bag(bag, slot);
    if !clear_and_validate_cursor_keystone(state, item_id, location)? {
        return Ok(0);
    }

    let guid = item_guid_for_bag_slot(bag, slot, item_id);
    set_selected_keystone(state, guid, location, item_id)?;

    // VERIFIED (R88o.2 q2): the query callback requests this event after the
    // selection stores, including on a terminal no-row result.
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "CHALLENGE_MODE_KEYSTONE_SLOTTED",
        &[Val::Num(f64::from(item_id))],
    )?;
    Ok(0)
}

fn clear_and_validate_cursor_keystone(
    state: &mut LuaState,
    item_id: u32,
    location: KeystoneLocation,
) -> LuaResult<bool> {
    if ACTIVE == ClientProfile::WowForever {
        return validate_forever_cursor_key(state, item_id, location);
    }
    // INFERRED: the keystone goes back to its bag slot; the selection only locks it there.
    if !return_held_item(state)? {
        return Ok(false);
    }
    let sim = borrow_state(state)?;
    if !keystone_context_available(&sim) || sim.item_info(item_id).is_none() {
        return Ok(false);
    }
    let class_matches = item_id_is_keystone(&sim, item_id);
    let map_matches = class_matches && keystone_matches_current_map(&sim, location, item_id);
    drop(sim);
    if map_matches {
        return Ok(true);
    }

    clear_candidate_selection_lock(state, location)?;
    // SIMULATOR GAP (R88o.2 q2): code 1013 is verified, but its native
    // publication route and exact text are unknown; do not emit guessed text.
    Ok(false)
}

/// Clear the cursor without a loss. `false`: another item has the source slot.
fn return_held_item(state: &mut LuaState) -> LuaResult<bool> {
    super::cursor_return::return_then(
        state,
        crate::lua_api::globals::real::cursor_model::clear_retaining_equip_lock,
    )
}

/// Forever's legacy bag pickup removes the held item. A successful slot request
/// returns that exact bag copy before retaining the selection lock.
fn validate_forever_cursor_key(
    state: &mut LuaState,
    item_id: u32,
    location: KeystoneLocation,
) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let valid = keystone_context_available(&sim)
        && item_id_is_keystone(&sim, item_id)
        && keystone_matches_current_map(&sim, location, item_id);
    if !valid {
        return Ok(false);
    }
    let KeystoneLocation::Bag(bag, slot) = location else {
        return Ok(false);
    };
    if sim.bag_items.contains_key(&(bag, slot)) {
        return Ok(false);
    }
    let Some(item) = crate::c_api::container_inventory::read_cursor_bag_item(&sim) else {
        return Ok(false);
    };
    sim.bag_items.insert((bag, slot), item);
    drop(sim);
    crate::lua_api::globals::real::cursor_model::clear_retaining_equip_lock(state)?;
    Ok(true)
}

fn keystone_context_available(sim: &crate::lua_api::SimState) -> bool {
    // INFERRED (R88o.2 q2/q3): `PlayerState::present` proxies opaque-context
    // availability; it does not establish the native context's identity.
    sim.player.present
}

fn keystone_matches_current_map(
    sim: &crate::lua_api::SimState,
    location: KeystoneLocation,
    item_id: u32,
) -> bool {
    let challenge_id = sim
        .keystone
        .item_modifiers
        .get(&location)
        .filter(|(observed_id, _)| *observed_id == item_id)
        .and_then(|(_, modifiers)| {
            modifiers
                .iter()
                .find(|(kind, _)| *kind == CHALLENGE_MAP_ITEM_MODIFIER_ID)
        })
        // VERIFIED (R88o.2 q2): an absent modifier uses lookup key zero.
        .map_or(UNSPECIFIED_CHALLENGE_MODE_ID, |(_, value)| *value);
    if ACTIVE == ClientProfile::WowForever {
        return sim
            .challenge_run
            .maps
            .get(&(challenge_id as i32))
            .is_some_and(|map| Some(map.map_id as u32) == sim.keystone.current_map_selector);
    }
    let maps = sim_data::map_challenge_modes::MAPS;
    maps.binary_search_by_key(&challenge_id, |row| row.0)
        .ok()
        .is_some_and(|index| {
            u32::from(maps[index].1)
                == sim
                    .keystone
                    .current_map_selector
                    .unwrap_or(ABSENT_CURRENT_MAP_ID)
        })
}

fn clear_candidate_selection_lock(
    state: &mut LuaState,
    location: KeystoneLocation,
) -> LuaResult<()> {
    let unlocked = {
        let mut sim = borrow_state_mut(state)?;
        let was_locked = sim.keystone.is_locked(location);
        sim.keystone.reason_one_locks.remove(&location);
        let is_locked = sim.keystone.is_locked(location);
        (was_locked && !is_locked && location_exists(&sim, location)).then_some(location)
    };
    if let Some(location) = unlocked {
        crate::c_api::item_spell::item_equip::dispatch_lock_transition(
            state,
            item_slot(location),
            false,
        )?;
    }
    Ok(())
}

fn cursor_keystone_item(state: &LuaState) -> LuaResult<Option<(i32, i32, u32)>> {
    // INFERRED (R88o.2 q2): this bag cursor maps the native owned-item GUID,
    // source-container GUID and source slot; other cursor inputs are not modeled.
    let sim = borrow_state(state)?;
    let Some(CursorInfo::Item {
        item_id,
        origin: CursorItemOrigin::Bag { bag, slot },
        ..
    }) = sim.cursor_item.as_ref()
    else {
        return Ok(None);
    };
    Ok(Some((*bag, *slot, *item_id)))
}

fn set_selected_keystone(
    state: &mut LuaState,
    guid: String,
    location: KeystoneLocation,
    item_id: u32,
) -> LuaResult<()> {
    let (unlocked, locked) = update_keystone_selection_state(state, guid, location, item_id)?;
    if let Some(location) = unlocked {
        crate::c_api::item_spell::item_equip::dispatch_lock_transition(
            state,
            item_slot(location),
            false,
        )?;
    }
    if let Some(location) = locked {
        crate::c_api::item_spell::item_equip::dispatch_lock_transition(
            state,
            item_slot(location),
            true,
        )?;
    }
    Ok(())
}

fn update_keystone_selection_state(
    state: &mut LuaState,
    guid: String,
    location: KeystoneLocation,
    item_id: u32,
) -> LuaResult<(Option<KeystoneLocation>, Option<KeystoneLocation>)> {
    let mut sim = borrow_state_mut(state)?;
    let unlocked = if sim.keystone.selected_guid.is_some() {
        sim.keystone.selected_location.filter(|old_location| {
            let before = sim.keystone.is_locked(*old_location);
            sim.keystone.reason_one_locks.remove(old_location);
            let after = sim.keystone.is_locked(*old_location);
            before && !after && location_exists(&sim, *old_location)
        })
    } else {
        None
    };
    let was_locked = sim.keystone.is_locked(location);
    sim.keystone.reason_one_locks.insert(location);
    let locked =
        (!was_locked && sim.keystone.is_locked(location) && location_exists(&sim, location))
            .then_some(location);
    sim.keystone.selected_guid = Some(guid);
    sim.keystone.selected_item_id = Some(item_id);
    sim.keystone.selected_location = Some(location);
    // VERIFIED (R88o.2 q2): native stores mode, selected GUID, then associated GUID.
    // SIMULATOR GAP: mode and associated-GUID inputs are not modeled.
    Ok((unlocked, locked))
}

fn remove_keystone(state: &mut LuaState) -> LuaResult<u32> {
    let selected = {
        let sim = borrow_state(state)?;
        sim.keystone.selected_guid.clone().map(|guid| {
            (
                guid,
                sim.keystone.selected_item_id,
                sim.keystone.selected_location,
            )
        })
    };
    let Some((guid, item_id, location)) = selected else {
        state.push(Val::Bool(false));
        return Ok(1);
    };

    stage_removed_keystone_cursor(state, &guid, item_id, location)?;
    {
        let mut sim = borrow_state_mut(state)?;
        sim.keystone.selected_guid = None;
        sim.keystone.selected_mode = None;
        sim.keystone.selected_item_id = None;
        sim.keystone.selected_location = None;
    }
    // Do not call clear_keystone: RemoveKeystone has no explicit unlock path.
    state.push(Val::Bool(true));
    Ok(1)
}

fn stage_removed_keystone_cursor(
    state: &mut LuaState,
    guid: &str,
    selected_item_id: Option<u32>,
    selected_location: Option<KeystoneLocation>,
) -> LuaResult<()> {
    let permission_granted = {
        let sim = borrow_state(state)?;
        keystone_context_available(&sim) && sim.keystone.cursor_stage_permission == Some(true)
    };
    if !permission_granted {
        return Ok(());
    }

    if !return_held_item(state)? {
        return Ok(());
    }
    if !inferred::inferred_guid_category_is_nonzero(guid) {
        return Ok(());
    }
    let (Some(item_id), Some(origin)) = (
        selected_item_id,
        inferred::inferred_selected_bag_cursor_origin(selected_location),
    ) else {
        return Ok(());
    };
    if let Some((bag, item)) = take_selected_bag_item(state, selected_location, item_id)? {
        crate::lua_api::globals::real::cursor_model::place_owned_item(state, item, origin)?;
        return super::new_items::publish_bag_receipt(state, bag);
    }

    crate::lua_api::globals::real::cursor_model::place(
        state,
        CursorInfo::Item {
            owned_identity: None,
            item_id,
            stack_count: inferred::inferred_keystone_cursor_stack_count(),
            origin,
            applied_transmog: None,
        },
    )
}

/// A pickup of this model takes the item out of its slot, so the keystone is not doubled.
fn take_selected_bag_item(
    state: &mut LuaState,
    location: Option<KeystoneLocation>,
    item_id: u32,
) -> LuaResult<Option<(i32, sim_inventory::BagItem)>> {
    let Some(KeystoneLocation::Bag(bag, slot)) = location else {
        return Ok(None);
    };
    let mut sim = borrow_state_mut(state)?;
    let selected = sim.bag_items.get(&(bag, slot));
    if selected.is_none_or(|item| item.item_id != item_id) {
        return Ok(None);
    }
    let item = sim.inventory_mut().remove_bag_item((bag, slot));
    Ok(item.map(|item| (bag, item)))
}

fn item_slot(location: KeystoneLocation) -> ItemSlot {
    match location {
        KeystoneLocation::Bag(bag, slot) => ItemSlot::Bag(bag, slot),
        KeystoneLocation::Equipment(slot) => ItemSlot::Equipment(slot),
    }
}

fn close_keystone_frame(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.keystone.receptacle_guid = None;
    Ok(0)
}

fn can_use_keystone_in_current_map(state: &mut LuaState) -> LuaResult<u32> {
    use crate::c_api::item_location::read_numeric_item_slot;

    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let location = match read_numeric_item_slot(state, value) {
        Some(ItemSlot::Bag(bag, slot)) => KeystoneLocation::Bag(bag, slot),
        Some(ItemSlot::Equipment(slot)) => KeystoneLocation::Equipment(slot),
        None => {
            return Err(rilua::runtime_error(
                "CanUseKeystoneInCurrentMap requires an item location",
            ));
        }
    };
    let item_id = crate::c_api::item_spell::location_item(state, value)
        .map(|(id, _)| id)
        .ok_or_else(|| {
            rilua::runtime_error("CanUseKeystoneInCurrentMap requires an existing item")
        })?;
    let sim = borrow_state(state)?;
    let result = keystone_matches_current_map(&sim, location, item_id);
    drop(sim);
    state.push(Val::Bool(result));
    Ok(1)
}

fn clear_keystone(state: &mut LuaState) -> LuaResult<u32> {
    let unlocked = {
        let mut sim = borrow_state_mut(state)?;
        if sim.keystone.selected_guid.is_none() {
            return Ok(0);
        }
        let location = sim.keystone.selected_location;
        location.filter(|location| {
            let before = sim.keystone.is_locked(*location);
            sim.keystone.reason_one_locks.remove(location);
            let after = sim.keystone.is_locked(*location);
            before && !after && location_exists(&sim, *location)
        })
    };
    if let Some(location) = unlocked {
        dispatch_keystone_unlock_events(state, location)?;
    }
    let mut sim = borrow_state_mut(state)?;
    sim.keystone.selected_guid = None;
    sim.keystone.selected_item_id = None;
    sim.keystone.selected_location = None;
    sim.keystone.selected_mode = None;
    Ok(0)
}

fn dispatch_keystone_unlock_events(
    state: &mut LuaState,
    location: KeystoneLocation,
) -> LuaResult<()> {
    let args = match location {
        KeystoneLocation::Bag(bag, slot) => {
            vec![Val::Num(f64::from(bag)), Val::Num(f64::from(slot))]
        }
        KeystoneLocation::Equipment(slot) => vec![Val::Num(f64::from(slot))],
    };
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "ITEM_LOCK_CHANGED",
        &args,
    )?;
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(state, "ITEM_UNLOCKED", &args)
}

fn location_exists(sim: &crate::lua_api::SimState, location: KeystoneLocation) -> bool {
    match location {
        KeystoneLocation::Bag(bag, slot) => sim.inventory().get_bag_item(bag, slot).is_some(),
        KeystoneLocation::Equipment(slot) => {
            sim.player.equipped_items.contains_key(&slot)
                || sim
                    .bag_info
                    .values()
                    .any(|bag| bag.inventory_slot == Some(slot) && bag.item_id.is_some())
        }
    }
}

fn get_challenge_completion_info(state: &mut LuaState) -> LuaResult<u32> {
    let completion = borrow_state(state)?.challenge_completion.clone();
    let info = create_table_with_capacity(state, 12);
    state.push(info);
    set_completion_fields(state, info, &completion);
    let members = create_table(state);
    table_set_static(state, info, "members", members);
    for (index, member) in completion.members.iter().enumerate() {
        let row = create_table_with_capacity(state, 2);
        crate::c_api::helpers::set_table_array(state, members, index as i64 + 1, row);
        let guid = create_string(state, &member.member_guid);
        table_set_static(state, row, "memberGUID", guid);
        let name = create_string(state, &member.name);
        table_set_static(state, row, "name", name);
    }
    Ok(1)
}

fn set_completion_fields(state: &mut LuaState, info: Val, completion: &ChallengeCompletionInfo) {
    set_completion_numbers(state, info, completion);
    set_completion_flags(state, info, completion);
    table_set_static(
        state,
        info,
        "oldOverallDungeonScore",
        completion
            .old_overall_dungeon_score
            .map_or(Val::Nil, Val::Num),
    );
    table_set_static(
        state,
        info,
        "newOverallDungeonScore",
        completion
            .new_overall_dungeon_score
            .map_or(Val::Nil, Val::Num),
    );
}

fn set_completion_numbers(state: &mut LuaState, info: Val, completion: &ChallengeCompletionInfo) {
    for (name, value) in [
        (
            "mapChallengeModeID",
            f64::from(completion.map_challenge_mode_id),
        ),
        ("level", f64::from(completion.level)),
        ("time", completion.time),
        (
            "keystoneUpgradeLevels",
            f64::from(completion.keystone_upgrade_levels),
        ),
    ] {
        table_set_static(state, info, name, Val::Num(value));
    }
}

fn set_completion_flags(state: &mut LuaState, info: Val, completion: &ChallengeCompletionInfo) {
    for (name, value) in [
        ("onTime", completion.on_time),
        ("practiceRun", completion.practice_run),
        ("isMapRecord", completion.is_map_record),
        ("isAffixRecord", completion.is_affix_record),
        ("isEligibleForScore", completion.is_eligible_for_score),
    ] {
        table_set_static(state, info, name, Val::Bool(value));
    }
}

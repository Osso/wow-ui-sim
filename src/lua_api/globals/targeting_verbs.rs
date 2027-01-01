//! SimState-backed implementations of WoW player targeting globals.
//!
//! Migrated off `GLOBAL_NIL_STUBS` in `stubs/global_stubs.rs`. Each function
//! reads and writes `SimState::current_target`, `current_focus`,
//! `previous_target`, and `enemy_pool` then queues the matching WoW event.
//!
//! | Global               | Event fired                |
//! |----------------------|----------------------------|
//! | `TargetUnit`         | `PLAYER_TARGET_CHANGED`    |
//! | `FocusUnit`          | `PLAYER_FOCUS_CHANGED`     |
//! | `AssistUnit`         | `PLAYER_TARGET_CHANGED`    |
//! | `ClearTarget`        | `PLAYER_TARGET_CHANGED`    |
//! | `ClearFocus`         | `PLAYER_FOCUS_CHANGED`     |
//! | `IsTargetLoose`      | none (query only)          |
//! | `CanBeRaidTarget`    | none (query only)          |
//! | `GetRaidTargetIndex` | none (query only)          |
//! | `SetRaidTarget`      | `RAID_TARGET_UPDATE`       |
//! | `SetRaidTargetIcon`  | `RAID_TARGET_UPDATE`       |
//! | `TargetLastTarget`   | `PLAYER_TARGET_CHANGED`    |
//! | `TargetNearestEnemy` | `PLAYER_TARGET_CHANGED`    |
//! | `TargetNearestFriend`| `PLAYER_TARGET_CHANGED`    |
//!
//! `TargetUnit` resolves the supplied unit token against the current sim
//! state using the same token set as `UnitExists` / `UnitName`. Unrecognised
//! tokens are a silent no-op (matches real WoW: targeting an invalid unit
//! does nothing).
//!
//! Retail world observations drive spatial nearest selection. Order-only
//! enemy and party input remains separate; empty candidate sets leave selection unchanged.

use crate::lua_api::game_data::PartyMember;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, frame_ref};
use crate::lua_api::script_helpers::{
    ScriptRun, get_dispatch_script, get_event_listeners, run_script_entry_reporting,
};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_input::{NearestCategory, TargetInfo};
use std::borrow::Cow;

// ── Token resolution ──────────────────────────────────────────────────────────

/// Resolve a unit token to a `TargetInfo` snapshot from the current state.
/// Returns `None` for tokens that don't map to an existing unit.
fn resolve_token_to_target_info(
    state: &mut LuaState,
    token: &str,
) -> LuaResult<Option<TargetInfo>> {
    let st = borrow_state_mut(state)?;
    Ok(resolve_unit_snapshot(&st, token))
}

pub(crate) fn resolve_unit_snapshot(
    st: &crate::lua_api::state::SimState,
    token: &str,
) -> Option<TargetInfo> {
    unit_record(st, token).map(Cow::into_owned)
}

/// The unit of the token, without a copy if the state holds its record.
pub(crate) fn unit_record<'a>(
    st: &'a crate::lua_api::state::SimState,
    token: &str,
) -> Option<Cow<'a, TargetInfo>> {
    let token = token.to_ascii_lowercase();
    let token = if token == "softinteract" {
        st.soft_interact_target.as_deref()?
    } else {
        &token
    };
    match super::unit_api::canonical_unit(st, token) {
        "player" | "self" => Some(Cow::Owned(player_target_info(st))),
        "target" => st.current_target.as_ref().map(Cow::Borrowed),
        "focus" => st.current_focus.as_ref().map(Cow::Borrowed),
        other => resolve_party_token(st, other)
            .map(Cow::Owned)
            .or_else(|| resolve_enemy_token(st, other)),
    }
}

/// The unit of a cast. It is present exactly when `UnitExists` is true for the token.
/// `assumed_enemy` is the hostility of a unit for which the simulator has only a GUID.
pub(crate) fn cast_target_for_unit(
    sim: &SimState,
    token: &str,
    assumed_enemy: bool,
) -> Option<TargetInfo> {
    if !super::group_queries::unit_exists_in_state(sim, token) {
        return None;
    }
    if let Some(unit) = resolve_unit_snapshot(sim, token) {
        return Some(unit);
    }
    let guid = super::unit_misc::existing_guid_for_unit(sim, token)
        .unwrap_or_else(|| super::unit_misc::guid_for_unit(sim, token));
    target_snapshot_for_guid(sim, &guid).or_else(|| {
        let is_enemy = match token {
            "pet" | "vehicle" | "npc" | "questnpc" => false,
            other => sim.arena_opponents.contains_key(other) || assumed_enemy,
        };
        Some(TargetInfo {
            unit_id: token.to_string(),
            is_player: false,
            is_enemy,
            guid,
            health: 1,
            health_max: 1,
            ..player_target_info(sim)
        })
    })
}

fn primary_power_token(player: &crate::lua_api::state::PlayerState) -> &'static str {
    i8::try_from(player.power_type)
        .ok()
        .and_then(crate::spell_power::power_type_token)
        .unwrap_or("MANA")
}

fn player_target_info(st: &crate::lua_api::state::SimState) -> TargetInfo {
    TargetInfo {
        unit_id: "player".to_string(),
        name: st.player.name.clone(),
        class_index: st.player.class_index,
        level: st.player.level,
        health: st.player.health,
        health_max: st.player.health_max,
        power: st.player.power,
        power_max: st.player.power_max,
        power_type: st.player.power_type,
        power_type_name: primary_power_token(&st.player).to_string(),
        is_player: true,
        is_enemy: false,
        guid: super::unit_misc::guid_for_unit(st, "player"),
        has_vehicle_ui: st.player.has_vehicle_ui,
        interaction: Default::default(),
        classification: "normal".to_string(),
        creature_type: "Humanoid".to_string(),
        reaction: 5,
    }
}

fn resolve_party_token(st: &crate::lua_api::state::SimState, token: &str) -> Option<TargetInfo> {
    let idx = super::unit_api::active_group_member_index(st, token)?;
    st.party_members.get(idx).map(|member| {
        party_member_to_target_info(member, super::unit_misc::guid_for_unit(st, token))
    })
}

fn resolve_enemy_token<'a>(
    st: &'a crate::lua_api::state::SimState,
    token: &str,
) -> Option<Cow<'a, TargetInfo>> {
    let idx = token
        .strip_prefix("enemy")
        .and_then(|rest| rest.parse::<usize>().ok())
        .and_then(|n| n.checked_sub(1))?;
    if let Some(enemy) = st.enemy_pool.get(idx) {
        return Some(Cow::Borrowed(enemy));
    }
    (idx == 0).then(|| Cow::Owned(default_enemy_target_info()))
}

fn default_enemy_target_info() -> TargetInfo {
    TargetInfo {
        unit_id: "target".to_string(),
        name: "Hogger".to_string(),
        class_index: 1,
        level: 11,
        health: 85_000,
        health_max: 85_000,
        power: 0,
        power_max: 100,
        power_type: 1,
        power_type_name: "RAGE".to_string(),
        is_player: false,
        is_enemy: true,
        guid: "Creature-0-0-0-0-448-000001".to_string(),
        has_vehicle_ui: false,
        interaction: Default::default(),
        classification: "normal".to_string(),
        creature_type: "Humanoid".to_string(),
        reaction: 2,
    }
}

fn party_member_to_target_info(m: &PartyMember, guid: String) -> TargetInfo {
    TargetInfo {
        unit_id: "target".to_string(),
        name: m.name.clone(),
        class_index: m.class_index,
        level: m.level,
        health: m.health,
        health_max: m.health_max,
        power: m.power,
        power_max: m.power_max,
        power_type: m.power_type,
        power_type_name: m.power_type_name.clone(),
        is_player: true,
        is_enemy: false,
        guid,
        has_vehicle_ui: false,
        interaction: Default::default(),
        classification: "normal".to_string(),
        creature_type: "Humanoid".to_string(),
        reaction: 5,
    }
}

// ── Event helpers ─────────────────────────────────────────────────────────────

fn push_target_changed(state: &mut LuaState) -> LuaResult<()> {
    fire_event_now(state, "PLAYER_TARGET_CHANGED", &[]);
    sync_target_frame_visibility(state)?;
    Ok(())
}

fn push_focus_changed(state: &mut LuaState) -> LuaResult<()> {
    fire_event_now(state, "PLAYER_FOCUS_CHANGED", &[]);
    Ok(())
}

fn fire_event_now(state: &mut LuaState, event_name: &str, args: &[rilua::Val]) {
    for widget_id in get_event_listeners(state, event_name) {
        let Some(handler) = get_dispatch_script(state, widget_id, "OnEvent") else {
            continue;
        };
        if !matches!(handler.handler, rilua::Val::Function(_)) {
            continue;
        }
        let Ok(frame) = frame_ref(state, widget_id) else {
            continue;
        };
        let event_name_val = create_string(state, event_name);
        let mut call_args = Vec::with_capacity(args.len() + 2);
        call_args.push(frame);
        call_args.push(event_name_val);
        call_args.extend_from_slice(args);
        let _ = run_script_entry_reporting(state, ScriptRun::STORED, &handler, &call_args);
    }
}

fn sync_target_frame_visibility(state: &mut LuaState) -> LuaResult<()> {
    let show_target_frame = borrow_state(state)?.current_target.is_some();
    let mut sim = borrow_state_mut(state)?;
    let Some(target_frame_id) = sim.widgets.get_id_by_name("TargetFrame") else {
        return Ok(());
    };
    sim.set_frame_visible(target_frame_id, show_target_frame);
    Ok(())
}

// ── Globals ───────────────────────────────────────────────────────────────────

/// `TargetUnit(unit)` — resolve token, set `current_target`, snapshot previous.
pub fn target_unit(state: &mut LuaState) -> LuaResult<u32> {
    let token = match Option::<String>::from_stack(state, 1)? {
        Some(t) => t,
        None => return Ok(0),
    };
    let new_target = resolve_token_to_target_info(state, &token)?;
    select_target(state, new_target)
}

/// `FocusUnit(unit)` — resolve token, set `current_focus`.
pub fn focus_unit(state: &mut LuaState) -> LuaResult<u32> {
    let name = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let token = if name.is_empty() { "target" } else { &name };
    let new_focus = resolve_token_to_target_info(state, token)?;
    if name.is_empty() && new_focus.is_none() {
        return Ok(0);
    }
    {
        let mut st = borrow_state_mut(state)?;
        st.current_focus = new_focus;
    }
    push_focus_changed(state)?;
    Ok(0)
}

pub(crate) fn target_snapshot_for_guid(sim: &SimState, guid: &str) -> Option<TargetInfo> {
    let player = player_target_info(sim);
    if player.guid == guid {
        return Some(player);
    }
    if let Some(member) = group_member_record(sim, guid) {
        return Some(member);
    }
    sim.current_target
        .iter()
        .chain(sim.current_focus.iter())
        .chain(sim.enemy_pool.iter())
        .find(|unit| unit.guid == guid)
        .cloned()
}

fn group_member_record(sim: &SimState, guid: &str) -> Option<TargetInfo> {
    let index = super::unit_misc::party_index_for_guid(sim, guid)?;
    resolve_party_token(sim, &format!("party{}", index + 1))
}

/// Before members leave the group: a selected one stays selected with its last values.
/// UNKNOWN: whether the native client keeps the selection.
pub(crate) fn keep_selected_members(sim: &mut SimState) {
    let guids = [
        &sim.current_target,
        &sim.current_focus,
        &sim.previous_target,
    ]
    .map(|unit| unit.as_ref().map(|unit| unit.guid.clone()));
    let [target, focus, previous] =
        guids.map(|guid| guid.and_then(|guid| group_member_record(sim, &guid)));
    for (selection, member) in [
        (&mut sim.current_target, target),
        (&mut sim.current_focus, focus),
        (&mut sim.previous_target, previous),
    ] {
        if member.is_some() {
            *selection = member;
        }
    }
}

fn assisted_target_for_unit(sim: &SimState, token: &str) -> Option<TargetInfo> {
    let token = token.to_ascii_lowercase();
    resolve_unit_snapshot(sim, &token)?;
    let guid = sim.unit_target_guids.get(&token)?;
    target_snapshot_for_guid(sim, guid)
}

/// `AssistUnit(unit)` — select the supplied target of the named or current unit.
pub fn assist_unit(state: &mut LuaState) -> LuaResult<u32> {
    let name = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let token = if name.is_empty() { "target" } else { &name };
    let candidate = assisted_target_for_unit(&*borrow_state(state)?, token);
    select_candidate(state, candidate)
}

/// `ClearTarget()` — clear `current_target`, snapshot to `previous_target`.
pub fn clear_target(state: &mut LuaState) -> LuaResult<u32> {
    let cleared_target = {
        let mut st = borrow_state_mut(state)?;
        replace_target(&mut st, None)
    };
    push_target_changed(state)?;
    state.push(rilua::Val::Bool(cleared_target));
    Ok(1)
}

/// `ClearFocus()` — clear `current_focus`.
pub fn clear_focus(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.current_focus = None;
    push_focus_changed(state)?;
    Ok(0)
}

/// `IsTargetLoose()`: a soft target became the target. Soft target selection is not modeled, so
/// `A_Admin.SetTargetLoose` gives this state to the present target.
pub fn is_target_loose(state: &mut LuaState) -> LuaResult<u32> {
    let loose = borrow_state(state)?.target_is_loose;
    state.push(rilua::Val::Bool(loose));
    Ok(1)
}

pub(crate) fn set_target_loose(state: &mut LuaState) -> LuaResult<u32> {
    let loose = bool::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    sim.target_is_loose = loose && sim.current_target.is_some();
    Ok(0)
}

/// `CanBeRaidTarget(unit)` — true when the token resolves to a live unit.
pub fn can_be_raid_target(state: &mut LuaState) -> LuaResult<u32> {
    let token = match Option::<String>::from_stack(state, 1)? {
        Some(token) => token,
        None => {
            state.push(rilua::Val::Bool(false));
            return Ok(1);
        }
    };
    let can_mark = resolve_token_to_target_info(state, &token)?.is_some();
    state.push(rilua::Val::Bool(can_mark));
    Ok(1)
}

/// `GetRaidTargetIndex(unit)` — assigned unit icon, or nil for an unmarked unit.
pub fn get_raid_target_index(state: &mut LuaState) -> LuaResult<u32> {
    let target = match Option::<String>::from_stack(state, 1)? {
        Some(token) => resolve_token_to_target_info(state, &token)?,
        None => None,
    };
    let icon = match target {
        Some(target) => borrow_state(state)?
            .unit_raid_target_icons
            .get(&target.guid)
            .copied(),
        None => None,
    };
    state.push(icon.map_or(rilua::Val::Nil, |icon| rilua::Val::Num(icon as f64)));
    Ok(crate::lua_api::globals::real::unit_secret_predicates::finish_secret_returns(state, 1))
}

/// Search the eight user markers, including the starting index; zero means exhausted.
#[cfg(ptr_forever_api)]
fn get_next_available_raid_target_marker_index(state: &mut LuaState) -> LuaResult<u32> {
    let start = i32::from_stack(state, 1)?;
    if !(1..=8).contains(&start) {
        return Err(rilua::runtime_error("startIndex must be between 1 and 8"));
    }
    let reverse = Option::<bool>::from_stack(state, 2)?.unwrap_or(false);
    let wrap = Option::<bool>::from_stack(state, 3)?.unwrap_or(false);
    let allow_dead = Option::<bool>::from_stack(state, 4)?.unwrap_or(false);
    let occupied = occupied_raid_target_markers(state, allow_dead)?;
    let direction = if reverse { -1 } else { 1 };
    let next = (0..8)
        .map(|offset| start + offset * direction)
        .find_map(|index| {
            if !wrap && !(1..=8).contains(&index) {
                return None;
            }
            let index = (index - 1).rem_euclid(8) + 1;
            (!occupied[index as usize]).then_some(index)
        });
    state.push(rilua::Val::Num(next.unwrap_or(0) as f64));
    Ok(1)
}

#[cfg(ptr_forever_api)]
fn occupied_raid_target_markers(state: &LuaState, allow_dead: bool) -> LuaResult<[bool; 9]> {
    let sim = borrow_state(state)?;
    let mut occupied = [false; 9];
    for (guid, &marker) in &sim.unit_raid_target_icons {
        let unit = sim
            .current_target
            .iter()
            .chain(sim.current_focus.iter())
            .chain(sim.enemy_pool.iter())
            .find(|unit| &unit.guid == guid);
        let reusable = allow_dead && unit.is_some_and(|unit| unit.health <= 0 && unit.reaction < 5);
        if !reusable {
            occupied[marker as usize] = true;
        }
    }
    Ok(occupied)
}

fn read_raid_target_icon(state: &LuaState) -> LuaResult<u8> {
    match crate::lua_bridge::stack_val(state, 2) {
        rilua::Val::Num(index)
            if index.is_finite() && index.fract() == 0.0 && (0.0..=8.0).contains(&index) =>
        {
            Ok(index as u8)
        }
        _ => Err(rilua::runtime_error(
            "SetRaidTarget: index must be an integer from 0 to 8",
        )),
    }
}

/// Explicit simulator policy: assign/move one unit icon, or clear it with zero.
/// Notify synchronously after mutation, including repeated valid assignments.
pub fn set_raid_target(state: &mut LuaState) -> LuaResult<u32> {
    let Some(token) = Option::<String>::from_stack(state, 1)? else {
        return Ok(0);
    };
    let Some(target) = resolve_token_to_target_info(state, &token)? else {
        return Ok(0);
    };
    let icon = read_raid_target_icon(state)?;
    {
        let mut sim = borrow_state_mut(state)?;
        let icons = &mut sim.unit_raid_target_icons;
        icons.retain(|guid, assigned| guid != &target.guid && *assigned != icon);
        if icon != 0 {
            icons.insert(target.guid, icon);
        }
    }
    fire_event_now(state, "RAID_TARGET_UPDATE", &[]);
    Ok(0)
}

/// `TargetLastTarget()` — swap `current_target` ↔ `previous_target`.
pub fn target_last_target(state: &mut LuaState) -> LuaResult<u32> {
    let previous = borrow_state(state)?.previous_target.clone();
    select_candidate(state, previous)
}

pub(crate) fn replace_target(sim: &mut SimState, target: Option<TargetInfo>) -> bool {
    let previous = std::mem::replace(&mut sim.current_target, target);
    sim.target_is_loose = false;
    if let Some(hostile) = previous.as_ref().filter(|unit| unit.is_enemy) {
        let current_guid = sim.current_target.as_ref().map(|unit| &unit.guid);
        if Some(&hostile.guid) != current_guid {
            sim.previous_hostile_guid = Some(hostile.guid.clone());
        }
    }
    if let Some(friend) = previous
        .as_ref()
        .filter(|unit| unit.reaction >= 5 && !unit.is_enemy)
    {
        if sim.current_target.as_ref().map(|unit| &unit.guid) != Some(&friend.guid) {
            sim.previous_friendly_guid = Some(friend.guid.clone());
        }
    }
    let had_target = previous.is_some();
    sim.previous_target = previous;
    had_target
}

fn select_target(state: &mut LuaState, candidate: Option<TargetInfo>) -> LuaResult<u32> {
    replace_target(&mut *borrow_state_mut(state)?, candidate);
    push_target_changed(state)?;
    Ok(0)
}

fn select_candidate(state: &mut LuaState, candidate: Option<TargetInfo>) -> LuaResult<u32> {
    match candidate {
        Some(candidate) => select_target(state, Some(candidate)),
        None => Ok(0),
    }
}

fn target_last_enemy(state: &mut LuaState) -> LuaResult<u32> {
    let candidate = last_hostile_candidate(&*borrow_state(state)?);
    select_candidate(state, candidate)
}

// INFERRED: resolve the stored friendly identity against current modeled units.
fn target_last_friend(state: &mut LuaState) -> LuaResult<u32> {
    let candidate = {
        let sim = borrow_state(state)?;
        let player = player_target_info(&sim);
        let guid = sim.previous_friendly_guid.as_deref();
        eligible_party_candidates(&sim)
            .into_iter()
            .chain(std::iter::once(player))
            .chain(sim.current_focus.iter().cloned())
            .chain(sim.previous_target.iter().cloned())
            .find(|unit| Some(unit.guid.as_str()) == guid && unit.reaction >= 5 && !unit.is_enemy)
    };
    select_candidate(state, candidate)
}

#[cfg(feature = "retail-12-1-5")]
fn select_spatial_target(
    sim: &mut SimState,
    category: NearestCategory,
    reverse: bool,
) -> Option<TargetInfo> {
    sim_input::SpatialSelection {
        category,
        reverse,
        now_ms: sim.cached_clock_ms(),
        world: sim.nearest_target_world.as_ref()?,
        current: sim.current_target.as_ref(),
        facing: sim.player.facing.map(|facing| facing as f32),
    }
    .select(&mut sim.nearest_target_list)
}

/// `TargetDirectionEnemy(facing, coneAngle)` and `TargetDirectionFriend` (answer 647, A). The first
/// choice stays until `TargetDirectionFinished`. INFERRED: no change without a unit there.
#[cfg(feature = "retail-12-1-5")]
fn select_direction(state: &mut LuaState, category: NearestCategory) -> LuaResult<u32> {
    let direction = f64::from_stack(state, 1)? as f32;
    let cone = Option::<f64>::from_stack(state, 2)?.map(|angle| angle as f32);
    let candidate = {
        let sim = &mut *borrow_state_mut(state)?;
        if sim.holds_target_direction {
            return Ok(0);
        }
        let query = sim_input::DirectionQuery {
            category,
            direction,
            cone,
            facing: sim.player.facing.map(|facing| facing as f32),
        };
        let candidate = sim
            .nearest_target_world
            .as_ref()
            .and_then(|world| sim_input::nearest_in_direction(world, &query))
            .cloned();
        sim.holds_target_direction = candidate.is_some();
        candidate
    };
    select_candidate(state, candidate)
}

#[cfg(feature = "retail-12-1-5")]
fn register_direction(
    state: &mut LuaState,
    globals: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, globals, "TargetDirectionEnemy", |state| {
        select_direction(state, NearestCategory::Enemy)
    })?;
    table_set_rust_fn_static(state, globals, "TargetDirectionFriend", |state| {
        select_direction(state, NearestCategory::Friend)
    })?;
    table_set_rust_fn_static(state, globals, "TargetDirectionFinished", |state| {
        borrow_state_mut(state)?.holds_target_direction = false;
        Ok(0)
    })
}

/// `TargetToggle()` (answer 647, A): a target is cleared first, then the soft target becomes the target. The
/// simulator has no soft enemy and no soft friend, only the soft interaction unit.
#[cfg(modern_retail_api)]
fn target_toggle(state: &mut LuaState) -> LuaResult<u32> {
    if borrow_state(state)?.current_target.is_some() {
        clear_target(state)?;
    }
    let candidate = unit_record(&*borrow_state(state)?, "softinteract").map(Cow::into_owned);
    select_candidate(state, candidate)?;
    Ok(0)
}

/// `TargetTotem(slot)`; an empty or unknown slot changes nothing (answer 647, A).
#[cfg(modern_retail_api)]
fn target_totem(state: &mut LuaState) -> LuaResult<u32> {
    let Some((slot, totem)) = super::real::totems::active_totem_argument(state)? else {
        return Ok(0);
    };
    let unit = {
        let sim = borrow_state(state)?;
        TargetInfo {
            unit_id: format!("totem{slot}"),
            name: totem.name,
            is_player: false,
            guid: format!("Creature-0-0-0-0-{}-{slot:010X}", totem.spell_id),
            creature_type: "Totem".to_string(),
            health: 1,
            health_max: 1,
            ..player_target_info(&sim)
        }
    };
    select_target(state, Some(unit))
}

fn select_nearest(
    state: &mut LuaState,
    category: NearestCategory,
    from_supplied_order: impl FnOnce(&SimState, bool) -> Option<TargetInfo>,
) -> LuaResult<u32> {
    #[cfg(feature = "retail-12-1-5")]
    if borrow_state(state)?.nearest_target_world.is_some() {
        let reverse = Option::<bool>::from_stack(state, 1)?.unwrap_or(false);
        let candidate = select_spatial_target(&mut *borrow_state_mut(state)?, category, reverse);
        return select_candidate(state, candidate);
    }
    let reverse = category != NearestCategory::Friend
        && Option::<bool>::from_stack(state, 1)?.unwrap_or(false);
    let candidate = from_supplied_order(&*borrow_state(state)?, reverse);
    select_candidate(state, candidate)
}

fn target_nearest_friend_player(state: &mut LuaState) -> LuaResult<u32> {
    select_nearest(state, NearestCategory::FriendPlayer, |sim, reverse| {
        if !sim.party_group_active {
            return None;
        }
        let candidates: Vec<_> = eligible_party_candidates(sim)
            .into_iter()
            .filter(|unit| unit.is_player && unit.reaction >= 5 && !unit.is_enemy)
            .collect();
        cycle_candidate(&candidates, sim.current_target.as_ref(), reverse).cloned()
    })
}

fn last_hostile_candidate(sim: &SimState) -> Option<TargetInfo> {
    let guid = sim.previous_hostile_guid.as_deref()?;
    sim.enemy_pool
        .iter()
        .chain(sim.current_focus.iter())
        .chain(sim.previous_target.iter())
        .find(|unit| unit.guid == guid && unit.is_enemy)
        .cloned()
}

fn cycle_candidate<'a>(
    candidates: &'a [TargetInfo],
    current: Option<&TargetInfo>,
    reverse: bool,
) -> Option<&'a TargetInfo> {
    let current = current.and_then(|unit| candidates.iter().position(|c| c.guid == unit.guid));
    match (current, reverse) {
        (Some(index), false) => candidates.get(index + 1).or_else(|| candidates.first()),
        (Some(index), true) if index > 0 => candidates.get(index - 1),
        (_, true) => candidates.last(),
        (None, false) => candidates.first(),
    }
}

/// `TargetNearest([reverse])` takes enemies and friends alike (answer 548). Without supplied
/// positions the enemies come first, then the party; INFERRED order.
fn target_nearest(state: &mut LuaState) -> LuaResult<u32> {
    select_nearest(state, NearestCategory::Any, |sim, reverse| {
        let mut candidates = sim.enemy_pool.clone();
        if sim.party_group_active {
            candidates.extend(eligible_party_candidates(sim));
        }
        cycle_candidate(&candidates, sim.current_target.as_ref(), reverse).cloned()
    })
}

pub fn target_nearest_enemy(state: &mut LuaState) -> LuaResult<u32> {
    select_nearest(state, NearestCategory::Enemy, |sim, reverse| {
        cycle_candidate(&sim.enemy_pool, sim.current_target.as_ref(), reverse).cloned()
    })
}

fn target_nearest_enemy_player(state: &mut LuaState) -> LuaResult<u32> {
    select_nearest(state, NearestCategory::EnemyPlayer, |sim, reverse| {
        let candidates: Vec<_> = sim
            .enemy_pool
            .iter()
            .filter(|unit| unit.is_enemy && unit.is_player)
            .filter(|unit| !cfg!(feature = "client-wowforever") || unit.health > 0)
            .cloned()
            .collect();
        cycle_candidate(&candidates, sim.current_target.as_ref(), reverse).cloned()
    })
}

fn target_nearest_party_member(state: &mut LuaState) -> LuaResult<u32> {
    let reverse = Option::<bool>::from_stack(state, 1)?.unwrap_or(false);
    let candidate = {
        let sim = borrow_state(state)?;
        if !sim.party_group_active {
            return Ok(0);
        }
        let candidates = eligible_party_candidates(&sim);
        cycle_candidate(&candidates, sim.current_target.as_ref(), reverse).cloned()
    };
    select_candidate(state, candidate)
}

fn target_nearest_raid_member(state: &mut LuaState) -> LuaResult<u32> {
    let reverse = Option::<bool>::from_stack(state, 1)?.unwrap_or(false);
    let candidate = {
        let sim = borrow_state(state)?;
        if !super::unit_api::is_raid_group(&sim) {
            return Ok(0);
        }
        let candidates = eligible_party_candidates(&sim);
        cycle_candidate(&candidates, sim.current_target.as_ref(), reverse).cloned()
    };
    select_candidate(state, candidate)
}

// INFERRED stable name order for connected modeled candidates with no supplied
// threat or distance order. Party indices identify members, not priority.
fn eligible_party_candidates(sim: &SimState) -> Vec<TargetInfo> {
    let mut candidates: Vec<_> = sim
        .party_members
        .iter()
        .enumerate()
        .filter(|(_, member)| member.connected)
        .filter_map(|(index, _)| resolve_party_token(sim, &format!("party{}", index + 1)))
        .collect();
    candidates.sort_by(|left, right| left.name.cmp(&right.name));
    candidates
}

pub fn target_nearest_friend(state: &mut LuaState) -> LuaResult<u32> {
    select_nearest(state, NearestCategory::Friend, |sim, _| {
        sim.party_group_active
            .then(|| resolve_party_token(sim, "party1"))
            .flatten()
    })
}

// ── Admin setter ──────────────────────────────────────────────────────────────

/// `A_Admin.SetEnemyPool({name, level, class_index, is_enemy=true}, ...)`.
///
/// Replaces `SimState::enemy_pool` entirely. Each entry in the Lua array must
/// be a table with at minimum a `name` key. `level` defaults to 63,
/// `class_index` to 1. `is_enemy` is always forced true regardless of what
/// the caller passes.
pub fn admin_set_enemy_pool(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::admin_party_target_helpers::make_target_info;
    use crate::lua_api::methods::table_get;
    use rilua::Val;

    let nargs = state.top as i32 - state.base as i32;
    let mut pool: Vec<TargetInfo> = Vec::new();
    for i in 1..=nargs {
        let entry_val = crate::lua_bridge::stack_val(state, i);
        let Val::Table(_) = entry_val else {
            continue;
        };

        let name_val = table_get(state, entry_val, "name");
        let name = match name_val {
            Val::Str(s) => state
                .gc
                .string_arena
                .get(s)
                .map(|ls| String::from_utf8_lossy(ls.data()).into_owned())
                .unwrap_or_else(|| "Unknown".to_string()),
            _ => "Unknown".to_string(),
        };

        let level_val = table_get(state, entry_val, "level");
        let level = match level_val {
            Val::Num(n) => n as i32,
            _ => 63,
        };

        let class_val = table_get(state, entry_val, "class_index");
        let class_index = match class_val {
            Val::Num(n) => n as i32,
            _ => 1,
        };

        pool.push(make_target_info("target", &name, level, class_index, true));
    }
    borrow_state_mut(state)?.enemy_pool = pool;
    Ok(0)
}

// ── Registration ──────────────────────────────────────────────────────────────

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    use rilua::LuaApiMut;
    let state = lua.state_mut();
    let g = state.global;
    table_set_rust_fn_static(state, g, "TargetUnit", target_unit)?;
    table_set_rust_fn_static(state, g, "FocusUnit", focus_unit)?;
    table_set_rust_fn_static(state, g, "AssistUnit", assist_unit)?;
    table_set_rust_fn_static(state, g, "ClearTarget", clear_target)?;
    table_set_rust_fn_static(state, g, "ClearFocus", clear_focus)?;
    table_set_rust_fn_static(state, g, "IsTargetLoose", is_target_loose)?;
    table_set_rust_fn_static(state, g, "CanBeRaidTarget", can_be_raid_target)?;
    table_set_rust_fn_static(state, g, "GetRaidTargetIndex", get_raid_target_index)?;
    register_target_markers(state, g)?;
    register_enemy_player_cycle(state, g)?;
    register_raid_cycle(state, g)?;
    register_priority_highlight(state, g)?;
    register_target_history(state, g)
}

fn register_priority_highlight(
    state: &mut LuaState,
    globals: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    // TargetScriptDocumentation.lua:167–179 (Retail), :178–190 (Forever). On Mists, Era and
    // Anniversary the TARGETNEARESTENEMY body of the client's binding file calls both.
    if ACTIVE != ClientProfile::Wrath {
        table_set_rust_fn_static(
            state,
            globals,
            "TargetPriorityHighlightStart",
            priority_highlight_start,
        )?;
        table_set_rust_fn_static(
            state,
            globals,
            "TargetPriorityHighlightEnd",
            priority_highlight_end,
        )?;
    }
    Ok(())
}

/// VERIFIED R88h260 (70688): Start records flags, a deadline and the
/// selected GUID. The deadline value and visuals remain native-UNKNOWN.
#[derive(Debug, Default, PartialEq)]
pub struct PriorityHighlightRequest {
    pub active: bool,
    pub use_start_delay: bool,
    pub deadline: Option<f64>,
    pub saved_guid: Option<String>,
}

fn priority_highlight_start(state: &mut LuaState) -> LuaResult<u32> {
    let use_start_delay = Option::<bool>::from_stack(state, 1)?.unwrap_or(false);
    let mut sim = borrow_state_mut(state)?;
    sim.target_priority_highlight = PriorityHighlightRequest {
        active: true,
        use_start_delay,
        deadline: None,
        saved_guid: sim
            .current_target
            .as_ref()
            .map(|target| target.guid.clone()),
    };
    Ok(0)
}

fn priority_highlight_end(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.target_priority_highlight.active = false;
    Ok(0)
}

fn register_target_markers(
    state: &mut LuaState,
    g: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    #[cfg(ptr_forever_api)]
    table_set_rust_fn_static(
        state,
        g,
        "GetNextAvailableRaidTargetMarkerIndex",
        get_next_available_raid_target_marker_index,
    )?;
    table_set_rust_fn_static(state, g, "SetRaidTarget", set_raid_target)?;
    table_set_rust_fn_static(state, g, "SetRaidTargetIcon", set_raid_target)?;
    Ok(())
}

/// Every client has these commands: slash commands and binding bodies of each client call them.
fn register_enemy_player_cycle(
    state: &mut LuaState,
    globals: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    // TargetScriptDocumentation.lua:117 (Retail), :128 (Forever).
    // R88h229 verifies the Retail selector and direction, not candidate order.
    table_set_rust_fn_static(
        state,
        globals,
        "TargetNearestEnemyPlayer",
        target_nearest_enemy_player,
    )
}

fn register_raid_cycle(
    state: &mut LuaState,
    globals: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        globals,
        "TargetNearestRaidMember",
        target_nearest_raid_member,
    )
}

fn register_target_history(
    state: &mut LuaState,
    globals: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, globals, "TargetLastTarget", target_last_target)?;
    table_set_rust_fn_static(state, globals, "TargetNearest", target_nearest)?;
    #[cfg(modern_retail_api)]
    table_set_rust_fn_static(state, globals, "TargetToggle", target_toggle)?;
    #[cfg(modern_retail_api)]
    table_set_rust_fn_static(state, globals, "TargetTotem", target_totem)?;
    #[cfg(feature = "retail-12-1-5")]
    register_direction(state, globals)?;
    table_set_rust_fn_static(state, globals, "TargetNearestEnemy", target_nearest_enemy)?;
    table_set_rust_fn_static(state, globals, "TargetNearestFriend", target_nearest_friend)?;
    table_set_rust_fn_static(state, globals, "TargetLastEnemy", target_last_enemy)?;
    table_set_rust_fn_static(state, globals, "TargetLastFriend", target_last_friend)?;
    table_set_rust_fn_static(
        state,
        globals,
        "TargetNearestFriendPlayer",
        target_nearest_friend_player,
    )?;
    table_set_rust_fn_static(
        state,
        globals,
        "TargetNearestPartyMember",
        target_nearest_party_member,
    )?;
    Ok(())
}

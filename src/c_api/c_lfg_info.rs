//! `C_LFGInfo` probe surface backed by `SimState.lfg_category_info` and
//! `SimState.lfg_active_categories`.
//!
//! Migrates 4 entries off the namespace stub tables:
//!
//! - Group Finder and Dungeon Finder project separate supplied denial reasons.
//! - `C_LFGInfo.GetLFGCategoryInfo(categoryID)` — returns a table with
//!   `name` and `order` fields from `lfg_category_info`, or nil for
//!   unknown categories.
//! - `C_LFGInfo.GetSystemPanelData()` — returns a minimal table with
//!   `isAvailable = true` and `isAvailableAndEnabled = true`.
//! - `C_LFGInfo.IsLFGModeActiveForCategory(categoryID)` — returns true
//!   when the category id is in `lfg_active_categories`, false otherwise.

use crate::c_api::ensure_namespace;
use crate::c_api::helpers::set_table_array;
use crate::lua_api::globals::battlefield_lfg_probes::dungeon_locks::dungeon_locks;
use crate::lua_api::globals::real::admin_fields::optional_string;
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_api::state::{GameRuleKey, GameRuleValue, SimState};
use crate::lua_api::state_types::LfgCategoryInfo;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
use std::collections::HashSet;

#[cfg(modern_retail_api)]
mod cross_faction_queue;

/// INFERRED: select exactly the requested eligible wing before joining the
/// existing queue lifecycle. RaidFinder.lua:318 submits category and wing ID.
#[cfg(group_finder_api)]
pub(crate) fn select_single_queue(state: &LuaState) -> LuaResult<bool> {
    let (Val::Num(category), Val::Num(id)) = (stack_val(state, 1), stack_val(state, 2)) else {
        return Err(rilua::runtime_error(
            "Usage: JoinSingleLFG(LE_LFG_CATEGORY, lfgID)",
        ));
    };
    let (category, id) = (category as i32, id as i32);
    if !(1..=8).contains(&category) {
        return Err(rilua::runtime_error("Invalid category"));
    }
    let mut sim = borrow_state_mut(state)?;
    let eligible = sim.lfd_dungeons.iter().any(|dungeon| {
        dungeon.dungeon_id == id
            && sim.opens_finder_dungeon(dungeon)
            && single_queue_category_matches(&sim, category, dungeon)
    });
    if !eligible || id <= 0 {
        return Ok(false);
    }
    sim.lfg_queued_dungeons
        .insert(category, std::collections::BTreeSet::from([id]));
    Ok(true)
}

/// INFERRED: the raid wings of `GetRFDungeonInfo` are the Raid Finder category.
/// Other categories need a supplied category entry; no native mapping was recovered.
#[cfg(group_finder_api)]
fn single_queue_category_matches(
    sim: &SimState,
    category: i32,
    dungeon: &crate::lua_api::state_types::LfdDungeonInfo,
) -> bool {
    const RAID_FINDER: i32 = 3; // LE_LFG_CATEGORY_RF
    sim.lfg_queue_entries
        .iter()
        .any(|entry| entry.category_id == category && entry.entry_id == dungeon.dungeon_id)
        || (category == RAID_FINDER && dungeon.is_raid_wing())
}

/// INFERRED: cancel only the selected queue or matching proposal.
#[cfg(group_finder_api)]
pub(crate) fn leave_single_queue(state: &mut LuaState) -> LuaResult<(bool, bool)> {
    let category = i32::from_stack(state, 1)?;
    let id = i32::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let removed = sim
        .lfg_queued_dungeons
        .get_mut(&category)
        .is_some_and(|ids| ids.remove(&id));
    if sim
        .lfg_queued_dungeons
        .get(&category)
        .is_some_and(|ids| ids.is_empty())
    {
        sim.lfg_queued_dungeons.remove(&category);
        sim.lfg_active_categories.remove(&category);
    }
    if sim.lfg_active_categories.is_empty() {
        sim.lfg_queue_pop_due_at = None;
    }
    let proposal = sim
        .lfg_active_proposal
        .as_ref()
        .is_some_and(|p| p.category == category && p.dungeon_id == id);
    if proposal {
        sim.lfg_active_proposal = None;
    }
    Ok((removed, proposal))
}

// Enum values: Forever 70707 LFGConstantsDocumentation.lua:126–135.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum PremadeGroupFinderStyle {
    Disabled = 0,
    Mainline = 1,
    Vanilla = 2,
}

impl Default for PremadeGroupFinderStyle {
    fn default() -> Self {
        // INFERRED (R88h94): the supplied Forever scenario uses the selected
        // Camelot Vanilla UI. INFERRED: PTR is a Retail-line client; its
        // Blizzard_Game/Shared/Game.lua:75-88 opens no Group Finder when
        // Disabled. Preserve other profiles' existing service state.
        match crate::client_profile::ACTIVE {
            crate::client_profile::ClientProfile::WowForever => Self::Vanilla,
            crate::client_profile::ClientProfile::Ptr => Self::Mainline,
            _ => Self::Disabled,
        }
    }
}

/// `Enum.GameRule.PremadeGroupFinderStyle`.
const STYLE_GAME_RULE: i32 = 93;

/// VERIFIED on Mists 5.5.4 (clean room request 90): the style is game rule 93, Disabled when
/// the rule is absent. INFERRED on Forever, where a live realm sends the rule with 2. The other
/// profiles keep the style field.
const STYLE_IS_A_GAME_RULE: bool = matches!(
    crate::client_profile::ACTIVE,
    crate::client_profile::ClientProfile::Mists | crate::client_profile::ClientProfile::WowForever
);

pub(crate) fn current_style(state: &LuaState) -> LuaResult<i64> {
    Ok(style_of(&*borrow_state(state)?))
}

pub(crate) fn style_of(sim: &SimState) -> i64 {
    if !STYLE_IS_A_GAME_RULE {
        return sim.premade_group_finder_style as i64;
    }
    let rule = sim.game_rules.rules.get(&GameRuleKey::Id(STYLE_GAME_RULE));
    rule.map_or(PremadeGroupFinderStyle::Disabled as i64, |rule| rule.as_int)
}

// Forever LFGListInfoDocumentation.lua:385–392.
pub(crate) fn get_premade_group_finder_style(state: &mut LuaState) -> LuaResult<u32> {
    let style = current_style(state)?;
    state.push(Val::Num(style as f64));
    Ok(1)
}

// Forever LFGInfoDocumentation.lua:209–217; both UI routes consume this service.
pub(crate) fn is_group_finder_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = current_style(state)? != PremadeGroupFinderStyle::Disabled as i64;
    state.push(Val::Bool(enabled));
    Ok(1)
}

pub(crate) fn admin_set_premade_group_finder_style(state: &mut LuaState) -> LuaResult<u32> {
    let style = match stack_val(state, 1) {
        Val::Num(0.0) => PremadeGroupFinderStyle::Disabled,
        Val::Num(1.0) => PremadeGroupFinderStyle::Mainline,
        Val::Num(2.0) => PremadeGroupFinderStyle::Vanilla,
        _ => {
            return Err(rilua::runtime_error(
                "SetPremadeGroupFinderStyle: invalid enum value",
            ));
        }
    };
    let mut sim = borrow_state_mut(state)?;
    sim.premade_group_finder_style = style;
    if STYLE_IS_A_GAME_RULE {
        let rule = GameRuleValue::from_number(f64::from(style as u8));
        let key = GameRuleKey::Id(STYLE_GAME_RULE);
        sim.game_rules.set_rule(key, Some(rule));
    }
    Ok(0)
}

pub(crate) fn register_c_lfg_info_surface(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_LFGInfo")?;
    register_access_methods(state, table_ref)?;
    register_category_methods(state, table_ref)?;
    register_dungeon_methods(state, table_ref)?;
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        register_queue_state_methods(state, table_ref)?;
    }
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        // LFGInfoDocumentation.lua:85-91 is byte-identical on Retail and Forever.
        table_set_rust_fn_static(
            state,
            table_ref,
            "ConfirmLfgExpandSearch",
            confirm_expand_search,
        )?;
    }
    #[cfg(classic_client_api)]
    table_set_rust_fn_static(state, table_ref, "GetLevelUpInstances", level_up_instances)?;
    register_service_availability(state, table_ref)?;
    register_active_dungeon_name(state, table_ref)
}

fn register_service_availability(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if ACTIVE != ClientProfile::Wrath {
        super::lfr_availability::register(state, table)?;
    }
    if matches!(
        ACTIVE,
        ClientProfile::Retail
            | ClientProfile::Ptr
            | ClientProfile::Mists
            | ClientProfile::WowForever
    ) {
        super::scenario_finder_availability::register(state, table)?;
    }
    #[cfg(modern_retail_api)]
    cross_faction_queue::register(state, table)?;
    Ok(())
}

/// `GetLevelUpInstances(level, isRaid)`: the instances of the classic level-up display.
/// INFERRED: the finder rows whose first level is this one, without the random queues.
#[cfg(classic_client_api)]
fn level_up_instances(state: &mut LuaState) -> LuaResult<u32> {
    let level = i32::from_stack(state, 1)?;
    let raid = bool::from_stack(state, 2)?;
    let ids: Vec<_> = borrow_state(state)?
        .lfd_dungeons
        .iter()
        .filter(|row| row.dungeon_id > 0 && !row.is_random)
        .filter(|row| row.min_level == level && row.is_raid() == Some(raid))
        .map(|row| row.dungeon_id)
        .collect();
    let result = create_table(state);
    state.push(result);
    for (index, id) in ids.into_iter().enumerate() {
        set_table_array(state, result, index as i64 + 1, Val::Num(f64::from(id)));
    }
    Ok(1)
}

fn confirm_expand_search(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    if sim
        .lfg_expand_prompt
        .as_ref()
        .is_some_and(|(key, _)| *key != 0)
    {
        sim.lfg_expand_prompt = None;
    }
    Ok(0)
}

#[cfg(modern_retail_api)]
fn register_active_dungeon_name(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    // Forever 70707 LFGInfoDocumentation.lua:119 matches the shared declaration.
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetActiveLFGDungeonName",
        get_active_lfg_dungeon_name,
    )
}

#[cfg(not(modern_retail_api))]
fn register_active_dungeon_name(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    // Keep the namespace fallback from fabricating this PTR-only method.
    crate::c_api::mark_namespace_keys_removed(state, table_ref, &["GetActiveLFGDungeonName"]);
    Ok(())
}

#[cfg(modern_retail_api)]
fn get_active_lfg_dungeon_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = {
        let sim = borrow_state(state)?;
        match sim.world.instance_lfg_dungeon_id {
            None => String::new(),
            Some(id) => sim
                .lfd_dungeons
                .iter()
                .find(|dungeon| dungeon.dungeon_id == id)
                .map(|dungeon| dungeon.name.clone())
                .ok_or_else(|| {
                    rilua::runtime_error(format!(
                        "C_LFGInfo.GetActiveLFGDungeonName: instance LFG dungeon ID {id} is absent from lfd_dungeons"
                    ))
                })?,
        }
    };
    let result = create_string(state, &name);
    state.push(result);
    Ok(1)
}

fn register_access_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "CanPlayerUseGroupFinder",
        can_player_use_group_finder,
    )?;
    table_set_rust_fn_static(state, table_ref, "CanPlayerUseLFD", can_player_use_lfd)?;
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        // LFGInfoDocumentation.lua:46–53 across non-Wrath profiles.
        table_set_rust_fn_static(state, table_ref, "CanPlayerUseLFR", can_player_use_lfr)?;
    }
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        table_set_rust_fn_static(
            state,
            table_ref,
            "IsGroupFinderEnabled",
            is_group_finder_enabled,
        )?;
        // LFGInfoDocumentation.lua:156 (Classic), :237 (the others).
        table_set_rust_fn_static(state, table_ref, "IsLFDEnabled", is_lfd_enabled)?;
    }
    table_set_rust_fn_static(
        state,
        table_ref,
        "CanPlayerUsePremadeGroup",
        can_player_use_premade_group,
    )?;
    Ok(())
}

fn can_player_use_lfr(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: the simulator supplies eligibility and the client's failure text.
    let (allowed, reason) = borrow_state(state)?.lfr_access.clone();
    let reason = create_string(state, &reason);
    state.push(Val::Bool(allowed));
    state.push(reason);
    Ok(2)
}

fn register_category_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetLFGCategoryInfo",
        get_lfg_category_info,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetSystemPanelData",
        get_system_panel_data,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "IsLFGModeActiveForCategory",
        is_lfg_mode_active_for_category,
    )?;
    Ok(())
}

fn register_queue_state_methods(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table,
        "GetAllEntriesForCategory",
        get_all_entries_for_category,
    )?;
    // LFGInfoDocumentation.lua:159.
    table_set_rust_fn_static(state, table, "GetLFDLockStates", get_lfd_lock_states)?;
    table_set_rust_fn_static(state, table, "HideNameFromUI", hide_name_from_ui)
}

/// INFERRED (R88da, R88h272 pending for audit retail-visible-ui-63 rank 5):
/// supplied queue entries win; unconfigured LFD/RF categories publish the
/// rows of `lfd_dungeons` in the lists of the finder, so the
/// stock Dungeon/Raid Finder frames are non-empty. Other categories stay
/// supplied-only.
fn get_all_entries_for_category(state: &mut LuaState) -> LuaResult<u32> {
    let category = i32::from_stack(state, 1)?;
    let entries: Vec<i32> = {
        let sim = borrow_state(state)?;
        let supplied: Vec<i32> = sim
            .lfg_queue_entries
            .iter()
            .filter(|entry| entry.category_id == category)
            .map(|entry| entry.entry_id)
            .collect();
        if supplied.is_empty() {
            stock_fallback_entries(&sim, category)
        } else {
            supplied
        }
    };
    let result = create_table(state);
    for (index, entry_id) in entries.iter().enumerate() {
        set_table_array(
            state,
            result,
            index as i64 + 1,
            Val::Num(f64::from(*entry_id)),
        );
    }
    state.push(result);
    Ok(1)
}

fn stock_fallback_entries(sim: &crate::lua_api::SimState, category: i32) -> Vec<i32> {
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        stock_lfg_entries(sim, category)
    } else {
        Vec::new()
    }
}

fn stock_lfg_entries(sim: &crate::lua_api::SimState, category: i32) -> Vec<i32> {
    const LFD: i32 = 1;
    const RF: i32 = 3;
    sim.lfd_dungeons
        .iter()
        .filter(|dungeon| dungeon.dungeon_id > 0)
        .filter(|dungeon| match category {
            LFD => dungeon.is_listed_dungeon() || dungeon.is_random_dungeon(),
            RF => dungeon.is_raid_wing(),
            _ => false,
        })
        .map(|dungeon| dungeon.dungeon_id)
        .collect()
}

/// INFERRED from Retail Blizzard_GroupFinder (R88da): return supplied lock rows.
fn get_lfd_lock_states(state: &mut LuaState) -> LuaResult<u32> {
    let locks: Vec<_> = dungeon_locks(&*borrow_state(state)?).cloned().collect();
    let result = create_table(state);
    for (index, lock) in locks.iter().enumerate() {
        let row = create_table(state);
        table_set(
            state,
            row.clone(),
            "lfgID",
            Val::Num(f64::from(lock.lfg_id)),
        );
        table_set(
            state,
            row.clone(),
            "reason",
            Val::Num(f64::from(lock.reason)),
        );
        table_set(state, row.clone(), "hideEntry", Val::Bool(lock.hide_entry));
        set_table_array(state, result, index as i64 + 1, row);
    }
    state.push(result);
    Ok(1)
}

/// INFERRED from the Retail model (R88da) and Forever docs: unsupplied IDs are visible; supplied rows set this flag.
fn hide_name_from_ui(state: &mut LuaState) -> LuaResult<u32> {
    let entry_id = i32::from_stack(state, 1)?;
    let hide_name = borrow_state(state)?
        .lfg_queue_entries
        .iter()
        .find(|entry| entry.entry_id == entry_id)
        .is_some_and(|entry| entry.hide_name);
    state.push(Val::Bool(hide_name));
    Ok(1)
}

/// Supplies queue entries and lock rows on every client.
pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    let builder = builder.set_function("SetLfgQueueData", set_lfg_queue_data)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let builder = builder
        .set_function("ShowLfgExpandSearchPrompt", show_expand_search_prompt)?
        .set_function("SetLfrAvailability", super::lfr_availability::supply)?
        .set_function("SetFinderAccess", set_finder_access)?;
    #[cfg(group_finder_api)]
    let builder = builder.set_function("SetLfgPartySlot", supply_party_slot)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let builder = builder.set_function(
        "SetScenarioFinderAvailability",
        super::scenario_finder_availability::supply,
    )?;
    Ok(builder)
}

pub(crate) fn register_party_identity_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    use rilua::LuaApiMut;
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        return Ok(());
    }
    LuaApiMut::register_function(lua, "GetPartyLFGID", party_slot_id)?;
    LuaApiMut::register_function(lua, "GetLFGCategoryForID", category_for_slot)?;
    Ok(())
}

#[cfg(group_finder_api)]
pub(crate) fn register_party_slot_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    use rilua::LuaApiMut;
    LuaApiMut::register_function(lua, "IsAllowedToUserTeleport", party_teleport_allowed)?;
    LuaApiMut::register_function(lua, "LFGTeleport", request_party_teleport)?;
    LuaApiMut::register_function(lua, "IsLFGComplete", party_lfg_complete)?;
    LuaApiMut::register_function(lua, "IsServerControlledBackfill", party_backfill_controlled)?;
    LuaApiMut::register_function(lua, "GetPartyLFGBackfillInfo", party_backfill_info)?;
    LuaApiMut::register_function(lua, "PartyLFGStartBackfill", request_party_backfill)
}

#[cfg(group_finder_api)]
fn party_backfill_info(state: &mut LuaState) -> LuaResult<u32> {
    let info = {
        let sim = borrow_state(state)?;
        eligible_backfill_dungeon(&sim).map(|(row, _)| {
            let raw = sim.lfg_backfill_dungeon_rows.get(&row.dungeon_id);
            (
                row.name.clone(),
                row.dungeon_id,
                row.type_id,
                classify_backfill(row.type_id, raw),
            )
        })
    };
    let Some((name, id, kind, value)) = info else {
        return Ok(0);
    };
    let name = crate::lua_api::methods::create_string(state, &name);
    state.push(name);
    state.push(Val::Num(f64::from(id)));
    state.push(Val::Num(f64::from(kind)));
    state.push(Val::Num(f64::from(value)));
    Ok(4)
}

/// Joined raw inputs for the native backfill classification (R88h197).
#[cfg(group_finder_api)]
#[derive(Debug, Clone, Copy)]
pub struct BackfillDungeonRow {
    pub stored_subtype: i32,
    pub map_instance_type: Option<i32>,
    pub difficulty_flags: Option<u32>,
}

#[cfg(group_finder_api)]
fn classify_backfill(type_id: i32, raw: Option<&BackfillDungeonRow>) -> i32 {
    if !matches!(type_id, 1 | 6) {
        return 0;
    }
    let Some(raw) = raw else { return 1 };
    if (3..=7).contains(&raw.stored_subtype) {
        return raw.stored_subtype + 1;
    }
    if raw.map_instance_type == Some(2) {
        return 3;
    }
    if raw.difficulty_flags.is_some_and(|flags| flags & 1 != 0) {
        return 2;
    }
    1
}

#[cfg(group_finder_api)]
fn request_party_backfill(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        let Some((row, category)) = eligible_backfill_dungeon(&sim) else {
            return Ok(0);
        };
        sim.party_lfg_observations.backfill_request = Some((row.dungeon_id, category));
    }
    state.push(Val::Bool(true));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn backfill_allowed(sim: &crate::lua_api::state::SimState) -> bool {
    sim.global_observations.party_lfg_backfill_allowed
}

/// `CanPartyLFGBackfill()` is always false on the classic clients.
#[cfg(classic_client_api)]
fn backfill_allowed(_sim: &crate::lua_api::state::SimState) -> bool {
    false
}

#[cfg(group_finder_api)]
fn eligible_backfill_dungeon(
    sim: &crate::lua_api::state::SimState,
) -> Option<(&crate::lua_api::state_types::LfdDungeonInfo, i32)> {
    if !sim.is_party_lfg || !backfill_allowed(sim) {
        return None;
    }
    let (id, category) = sim.party_lfg_slot?;
    let dungeon = sim.lfd_dungeons.iter().find(|row| row.dungeon_id == id)?;
    Some((dungeon, category))
}

fn party_slot_id(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let slot = if sim.is_party_lfg {
        sim.party_lfg_slot
    } else {
        None
    };
    drop(sim);
    state.push(Val::Num(slot.map_or(0, |(id, _)| id) as f64));
    Ok(1)
}

fn category_for_slot(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let category = sim
        .party_lfg_slot
        .filter(|(id, _)| sim.is_party_lfg && *id == slot)
        .map(|(_, category)| category)
        .or_else(|| unique_queue_category(&sim.lfg_queue_entries, slot));
    drop(sim);
    state.push(Val::Num(category.unwrap_or(0) as f64));
    Ok(1)
}

fn unique_queue_category(
    entries: &[crate::lua_api::state_types::collections::LfgQueueEntry],
    slot: i32,
) -> Option<i32> {
    let mut categories = entries
        .iter()
        .filter(|entry| entry.entry_id == slot)
        .map(|entry| entry.category_id);
    let first = categories.next()?;
    categories
        .all(|category| category == first)
        .then_some(first)
}

/// Independent host observations read by the active-party Queue Status path.
#[cfg(group_finder_api)]
#[derive(Clone, Copy, Debug, Default)]
pub struct LfgPartyObservations {
    teleport_allowed: bool,
    complete: bool,
    server_backfill: bool,
    /// Pending request direction, separate from instance arrival.
    pub teleport_request: Option<bool>,
    /// Local request (dungeon ID, queue category), not server acceptance.
    pub backfill_request: Option<(i32, i32)>,
}

#[cfg(group_finder_api)]
fn active_party_observations(state: &LuaState) -> LuaResult<LfgPartyObservations> {
    let sim = borrow_state(state)?;
    if sim.is_party_lfg && sim.party_lfg_slot.is_some() {
        Ok(sim.party_lfg_observations)
    } else {
        Ok(LfgPartyObservations::default())
    }
}

#[cfg(group_finder_api)]
fn party_teleport_allowed(state: &mut LuaState) -> LuaResult<u32> {
    let flag = active_party_observations(state)?.teleport_allowed;
    state.push(Val::Bool(flag));
    Ok(1)
}

#[cfg(group_finder_api)]
fn request_party_teleport(state: &mut LuaState) -> LuaResult<u32> {
    let leaving = bool::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if sim.is_party_lfg
        && sim.party_lfg_slot.is_some()
        && sim.party_lfg_observations.teleport_allowed
    {
        sim.party_lfg_observations.teleport_request = Some(leaving);
    }
    Ok(0)
}

#[cfg(group_finder_api)]
fn party_lfg_complete(state: &mut LuaState) -> LuaResult<u32> {
    let flag = active_party_observations(state)?.complete;
    state.push(Val::Bool(flag));
    Ok(1)
}

#[cfg(group_finder_api)]
fn party_backfill_controlled(state: &mut LuaState) -> LuaResult<u32> {
    let flag = active_party_observations(state)?.server_backfill;
    state.push(Val::Bool(flag));
    Ok(1)
}

#[cfg(group_finder_api)]
fn read_party_slot(state: &LuaState) -> LuaResult<Option<(i32, i32)>> {
    let Some(id) = Option::<i32>::from_stack(state, 1)? else {
        return Ok(None);
    };
    let category = i32::from_stack(state, 2)?;
    if id <= 0 || category <= 0 {
        return Err(rilua::runtime_error(
            "SetLfgPartySlot: positive slot and category required",
        ));
    }
    Ok(Some((id, category)))
}

#[cfg(group_finder_api)]
fn read_party_observations(state: &LuaState) -> LuaResult<LfgPartyObservations> {
    Ok(LfgPartyObservations {
        teleport_allowed: Option::<bool>::from_stack(state, 3)?.unwrap_or(false),
        complete: Option::<bool>::from_stack(state, 4)?.unwrap_or(false),
        server_backfill: Option::<bool>::from_stack(state, 5)?.unwrap_or(false),
        ..LfgPartyObservations::default()
    })
}

#[cfg(group_finder_api)]
fn supply_party_slot(state: &mut LuaState) -> LuaResult<u32> {
    let supplied = read_party_slot(state)?;
    let observations = if supplied.is_some() {
        read_party_observations(state)?
    } else {
        LfgPartyObservations::default()
    };
    let mut sim = borrow_state_mut(state)?;
    sim.is_party_lfg = supplied.is_some();
    sim.party_lfg_slot = supplied;
    sim.party_lfg_observations = observations;
    Ok(0)
}

/// `A_Admin.ShowLfgExpandSearchPrompt(key, data)`: stores the server prompt
/// (a non-negative integer key and an opaque string) and fires
/// `SHOW_LFG_EXPAND_SEARCH_PROMPT` (LFGInfoDocumentation.lua:488), which the
/// original `LFGEventFrame_OnEvent` turns into the `LFG_QUEUE_EXPAND` popup.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn show_expand_search_prompt(state: &mut LuaState) -> LuaResult<u32> {
    let key = f64::from_stack(state, 1)?;
    let data = String::from_stack(state, 2)?;
    if !(key.is_finite() && key >= 0.0 && key.fract() == 0.0 && key <= u64::MAX as f64) {
        return Err(rilua::runtime_error(
            "ShowLfgExpandSearchPrompt: key must be a non-negative integer",
        ));
    }
    borrow_state_mut(state)?.lfg_expand_prompt = Some((key as u64, data.into_bytes()));
    crate::lua_api::script_helpers::fire_named_event_state(
        state,
        "SHOW_LFG_EXPAND_SEARCH_PROMPT",
        &[],
    );
    Ok(0)
}

fn set_lfg_queue_data(state: &mut LuaState) -> LuaResult<u32> {
    let entry_rows = stack_val(state, 1);
    let lock_rows = stack_val(state, 2);
    let entries = read_lfg_queue_entries(state, entry_rows)?;
    let locks = read_lfg_lock_states(state, lock_rows)?;
    let mut sim = borrow_state_mut(state)?;
    sim.lfg_queue_entries = entries;
    sim.lfg_lock_states = locks;
    Ok(0)
}

fn read_lfg_queue_entries(
    state: &mut LuaState,
    value: Val,
) -> LuaResult<Vec<crate::lua_api::state_types::collections::LfgQueueEntry>> {
    read_array(state, value)?
        .into_iter()
        .map(|row| {
            let entry_id = read_lfg_integer(table_get(state, row.clone(), "entryID"), "entryID")?;
            let hide_name = match table_get(state, row.clone(), "hideName") {
                Val::Bool(value) => value,
                _ => return Err(rilua::runtime_error("LFG entry hideName must be boolean")),
            };
            Ok(crate::lua_api::state_types::collections::LfgQueueEntry {
                #[cfg(modern_retail_api)]
                premade_launch_count: read_launch_count(table_get(
                    state,
                    row.clone(),
                    "premadeLaunchCount",
                ))?,
                category_id: read_lfg_integer(table_get(state, row, "categoryID"), "categoryID")?,
                entry_id,
                hide_name,
            })
        })
        .collect()
}

#[cfg(modern_retail_api)]
fn read_launch_count(value: Val) -> LuaResult<Option<usize>> {
    if matches!(value, Val::Nil) {
        return Ok(None);
    }
    let value = read_lfg_integer(value, "premadeLaunchCount")?;
    if value <= 0 {
        return Err(rilua::runtime_error(
            "LFG premadeLaunchCount must be positive",
        ));
    }
    Ok(Some(value as usize))
}

fn read_lfg_lock_states(
    state: &mut LuaState,
    value: Val,
) -> LuaResult<Vec<crate::lua_api::state_types::collections::LfgLockState>> {
    read_array(state, value)?
        .into_iter()
        .map(|row| {
            let hide_entry = match table_get(state, row.clone(), "hideEntry") {
                Val::Bool(value) => value,
                _ => return Err(rilua::runtime_error("LFG lock hideEntry must be boolean")),
            };
            Ok(crate::lua_api::state_types::collections::LfgLockState {
                lfg_id: read_lfg_integer(table_get(state, row.clone(), "lfgID"), "lfgID")?,
                reason: read_lfg_integer(table_get(state, row.clone(), "reason"), "reason")?,
                hide_entry,
                sub_reasons: [
                    read_optional_integer(state, row, "subReason1")?.unwrap_or(0),
                    read_optional_integer(state, row, "subReason2")?.unwrap_or(0),
                ],
                text: optional_string(state, row, "A_Admin.SetLfgQueueData", "reasonText")?,
                role_id: read_optional_integer(state, row, "roleID")?,
            })
        })
        .collect()
}

fn read_optional_integer(state: &mut LuaState, row: Val, field: &str) -> LuaResult<Option<i32>> {
    match table_get(state, row, field) {
        Val::Nil => Ok(None),
        value => read_lfg_integer(value, field).map(Some),
    }
}

fn read_array(state: &LuaState, value: Val) -> LuaResult<Vec<Val>> {
    let Val::Table(reference) = value else {
        return Err(rilua::runtime_error("LFG supplied data must be an array"));
    };
    let table = state
        .gc
        .tables
        .get(reference)
        .ok_or_else(|| rilua::runtime_error("LFG supplied array is unavailable"))?;
    Ok((1..=table.len(&state.gc.string_arena))
        .map(|index| table.get_int(index as i64))
        .collect())
}

fn read_lfg_integer(value: Val, field: &str) -> LuaResult<i32> {
    match value {
        Val::Num(number) if number.is_finite() && number.fract() == 0.0 => {
            i32::try_from(number as i64)
                .map_err(|_| rilua::runtime_error(format!("LFG {field} is outside i32 range")))
        }
        _ => Err(rilua::runtime_error(format!(
            "LFG {field} must be an integer"
        ))),
    }
}

fn register_dungeon_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        table_set_rust_fn_static(
            state,
            table_ref,
            "GetDungeonInfo",
            crate::c_api::lfg_dungeon_catalog::dungeon_info,
        )?;
    }
    table_set_rust_fn_static(
        state,
        table_ref,
        "IsInLFGFollowerDungeon",
        is_in_lfg_follower_dungeon,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "IsLFGFollowerDungeon",
        is_lfg_follower_dungeon,
    )?;
    #[cfg(feature = "lair-state-queries")]
    table_set_rust_fn_static(
        state,
        table_ref,
        "IsInMatchmadeRaidWithoutRoleRequirements",
        is_in_matchmade_raid_without_role_requirements,
    )?;
    Ok(())
}

/// INFERRED: LFGUtil's `OverrideLFGSetRoleRestriction` lifts role restrictions
/// exactly for LFG-matched lairs, so a raid-sized group in one is the matchmade
/// raid without role requirements.
#[cfg(feature = "lair-state-queries")]
fn is_in_matchmade_raid_without_role_requirements(state: &mut LuaState) -> LuaResult<u32> {
    let in_raid = crate::lua_api::globals::group_queries::active_party_count(state)? >= 6;
    let lfg_lair = {
        let sim = borrow_state(state)?;
        sim.has_active_lair && sim.active_lair_is_lfg
    };
    state.push(Val::Bool(in_raid && lfg_lair));
    Ok(1)
}

// VERIFIED R88h167: the same player service publishes a Boolean and a string
// per question. The exact native success string is unknown.
#[derive(Clone)]
pub(crate) struct FinderAccess {
    allowed: bool,
    reason: String,
}

fn can_player_use_group_finder(state: &mut LuaState) -> LuaResult<u32> {
    let decision = borrow_state(state)?.group_finder_access.clone();
    push_finder_decision(state, decision)
}

/// INFERRED: a client has the Dungeon Finder when its `LFGDungeons` table has a random queue.
fn is_lfd_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.random_dungeons().next().is_some();
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn can_player_use_lfd(state: &mut LuaState) -> LuaResult<u32> {
    let decision = borrow_state(state)?.dungeon_finder_access.clone();
    push_finder_decision(state, decision)
}

fn push_finder_decision(state: &mut LuaState, decision: Option<FinderAccess>) -> LuaResult<u32> {
    use crate::client_profile::ACTIVE;
    let (allowed, reason) = match decision {
        Some(decision) => (decision.allowed, create_string(state, &decision.reason)),
        // INFERRED stock success: no denial text. Keep other profiles unchanged.
        None if ACTIVE.shares_retail_12_api() => (true, create_string(state, "")),
        None => (true, Val::Nil),
    };
    state.push(Val::Bool(allowed));
    state.push(reason);
    Ok(2)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_finder_access(state: &mut LuaState) -> LuaResult<u32> {
    let group_finder = read_finder_access(state, 1)?;
    let dungeon_finder = read_finder_access(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    sim.group_finder_access = Some(group_finder);
    sim.dungeon_finder_access = Some(dungeon_finder);
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn read_finder_access(state: &LuaState, index: i32) -> LuaResult<FinderAccess> {
    Ok(FinderAccess {
        allowed: bool::from_stack(state, index)?,
        reason: String::from_stack(state, index + 1)?,
    })
}

pub(crate) fn can_player_use_premade_group(state: &mut LuaState) -> LuaResult<u32> {
    let v = borrow_state(state)?.can_use_premade_group;
    state.push(Val::Bool(v));
    Ok(1)
}

fn get_lfg_category_info(state: &mut LuaState) -> LuaResult<u32> {
    let category_id = i32::from_stack(state, 1)?;
    let info = lookup_lfg_category_info(state, category_id)?;
    push_lfg_category_info(state, info);
    Ok(1)
}

fn lookup_lfg_category_info(
    state: &LuaState,
    category_id: i32,
) -> LuaResult<Option<LfgCategoryInfo>> {
    let sim = borrow_state(state)?;
    Ok(sim.lfg_category_info.get(&category_id).cloned())
}

fn push_lfg_category_info(state: &mut LuaState, info: Option<LfgCategoryInfo>) {
    let Some(info) = info else {
        state.push(Val::Nil);
        return;
    };
    let t = create_table(state);
    populate_lfg_category_table(state, t, &info);
    state.push(t);
}

fn populate_lfg_category_table(state: &mut LuaState, table: Val, info: &LfgCategoryInfo) {
    populate_lfg_category_identity_fields(state, table.clone(), info);
    populate_lfg_category_flag_fields(state, table, info);
}

fn populate_lfg_category_identity_fields(state: &mut LuaState, table: Val, info: &LfgCategoryInfo) {
    let name_val = create_string(state, &info.name);
    table_set(state, table.clone(), "name", name_val);
    table_set(state, table.clone(), "order", Val::Num(info.order as f64));
}

fn populate_lfg_category_flag_fields(state: &mut LuaState, table: Val, info: &LfgCategoryInfo) {
    table_set(
        state,
        table.clone(),
        "separateRecommended",
        Val::Bool(info.separate_recommended),
    );
    table_set(
        state,
        table.clone(),
        "preferCurrentArea",
        Val::Bool(info.prefer_current_area),
    );
    table_set(
        state,
        table.clone(),
        "allowCrossFaction",
        Val::Bool(info.allow_cross_faction),
    );
    table_set(
        state,
        table.clone(),
        "autoChooseActivity",
        Val::Bool(info.auto_choose_activity),
    );
    table_set(
        state,
        table,
        "showPlaystyleDropdown",
        Val::Bool(info.show_playstyle_dropdown),
    );
}

fn get_system_panel_data(state: &mut LuaState) -> LuaResult<u32> {
    let t = create_table(state);
    table_set(state, t, "isAvailable", Val::Bool(true));
    table_set(state, t, "isAvailableAndEnabled", Val::Bool(true));
    state.push(t);
    Ok(1)
}

fn is_lfg_mode_active_for_category(state: &mut LuaState) -> LuaResult<u32> {
    let category_id = i32::from_stack(state, 1)?;
    let active = {
        let sim = borrow_state(state)?;
        is_lfg_category_active(&sim.lfg_active_categories, category_id)
    };
    state.push(Val::Bool(active));
    Ok(1)
}

fn is_lfg_category_active(active_categories: &HashSet<i32>, category_id: i32) -> bool {
    active_categories.contains(&category_id)
}

/// `C_LFGInfo.IsInLFGFollowerDungeon()` -> bool.
fn is_in_lfg_follower_dungeon(state: &mut LuaState) -> LuaResult<u32> {
    let is_follower = {
        let sim = borrow_state(state)?;
        sim.world.in_instance
            && sim.world.instance_lfg_dungeon_id.is_some_and(|id| {
                sim.lfd_dungeons
                    .iter()
                    .find(|dungeon| dungeon.dungeon_id == id)
                    .is_some_and(|dungeon| dungeon.is_follower_dungeon)
            })
    };
    state.push(Val::Bool(is_follower));
    Ok(1)
}

/// `C_LFGInfo.IsLFGFollowerDungeon(dungeonID)` -> bool.
fn is_lfg_follower_dungeon(state: &mut LuaState) -> LuaResult<u32> {
    let dungeon_id = match stack_val(state, 1) {
        Val::Num(n) => n as i32,
        _ => {
            state.push(Val::Bool(false));
            return Ok(1);
        }
    };
    let is_follower = borrow_state(state)?
        .lfd_dungeons
        .iter()
        .find(|d| d.dungeon_id == dungeon_id)
        .map(|d| d.is_follower_dungeon)
        .unwrap_or(false);
    state.push(Val::Bool(is_follower));
    Ok(1)
}

/// `A_Admin.SetCanUsePremadeGroup(b?)` — no-arg defaults to true.
pub fn admin_set_can_use_premade_group(state: &mut LuaState) -> LuaResult<u32> {
    let v = Option::<bool>::from_stack(state, 1)?.unwrap_or(true);
    borrow_state_mut(state)?.can_use_premade_group = v;
    Ok(0)
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn register_forever_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function("SetActiveLfgDungeon", set_active_lfg_dungeon)
}

#[cfg(feature = "client-wowforever")]
fn set_active_lfg_dungeon(state: &mut LuaState) -> LuaResult<u32> {
    let id = Option::<i32>::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if id.is_some_and(|id| {
        !sim.lfd_dungeons
            .iter()
            .any(|dungeon| dungeon.dungeon_id == id)
    }) {
        return Err(rilua::runtime_error(
            "SetActiveLfgDungeon: unknown LFG dungeon ID",
        ));
    }
    sim.world.instance_lfg_dungeon_id = id;
    Ok(0)
}

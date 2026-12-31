//! Battlefield / LFG probe globals.
//!
//! Covers battlefield queue probes plus the LFD state used by Group Finder and
//! QueueStatusFrame. Most functions return seeded, inert server-state shapes
//! until the simulator models real queue matching.
//!
//! - `GetBattlefieldStatus` and `GetWorldPVPQueueStatus` reflect `SimState.battlefield_queue`.
//! - `GetBattlefieldInstanceRunTime()` → 0; entry timing is not modeled.
//! - `GetLFGDungeonInfo(dungeonID)`    → 21 values from `SimState.lfd_dungeons`.
//! - `GetLFGMode(category)`            → `("queued", nil)` after `JoinLFG`,
//!   `("proposal", nil)` after the queue-pop timer fires, otherwise `(nil, nil)`.
//! - `GetLFGDungeonNumEncounters(id)`  → `(numEncounters, numCompleted)`.
//! - `GetLFGDungeonEncounterInfo(id, idx)` → `(name, texture, isKilled)`.
//! - `GetLFDChoiceOrder()`             → array of dungeon IDs in seeded order.
//! - `GetNumRandomDungeons()`          → count of random-flagged LFD entries.
//! - `GetLFGRandomDungeonInfo(index)`  → `(id, name)` for 1-based random index.
//! - `GetRandomDungeonBestChoice()`    → first random dungeon id, or nil.
//! - `GetNumRFDungeons()`              → count of raid-finder entries.
//! - `GetRFDungeonInfo(index)`         → id plus dungeon info for a RF entry.
//! - `GetLFDLockPlayerCount()`         → 0. The sim has no LFD locks.
//! - `GetLFDLockInfo(dungeonID, idx)`  → all-nil. No lock data without queue.
//! - `GetLFDRoleLockInfo(id, roleID)`  → empty table. No role restrictions.
//! - `GetLFDChoiceCollapseState(t?)` and `GetLFDChoiceEnabledState(t?)` feed
//!   `LFGDungeonList_Setup`.
//! - `ClearAllLFGDungeons(category)`   → clears selected and active LFG mode.
//! - `SetLFGDungeon(category, id)`      → validates and records selected ids.
//! - `JoinLFG(category)`               → marks the category queued and schedules
//!   a proposal pop.
//! - `LeaveLFG(category)`              → clears queued/proposal state.
//! - `GetLFGProposal()`                → active proposal tuple or inert shape.
//! - `GetLFGProposalMember(index)`     → active proposal member tuple.
//! - `GetLFGProposalEncounter(index)`  → active proposal boss tuple.
//! - `GetLFGInfoServer(category, id?)` → queued server-info tuple consumed by
//!   Blizzard's Lua `GetLFGMode`.
//! - `GetLFGQueuedList(category, t?)`   → selected queue ids by category.
//! - `GetLFGQueueStats(category, id?)`  → queue-status display tuple.
//! - `GetLFGLockList()`                → empty table. No server locks.
//! - `GetBestRFChoice()`               → first seeded raid-finder dungeon, or nil.
//! - `GetRandomScenarioBestChoice()`   → nil. No scenario state. Same path.
//! - `GetLFGDungeonRewards(id)`        → 7 zeros + nil spellID. Called from
//!   `LFDQueueFrameRandom_UpdateFrame` when a random dungeon is selected.
//! - `GetLFGDungeonRewardCapInfo(id)`  → 11 nils. No currency cap data.
//! - `DungeonAppearsInRandomLFD(id)`   → LFD category for seeded dungeon ids.
//! - `IsLFGDungeonJoinable(dungeonID)` → `(isAvailableForAll, isAvailableForPlayer,
//!   hideIfNotJoinable, totalGroupSizeRequired)` from `lfd_dungeons` + `player.level`.

mod queue;
#[cfg(group_finder_api)]
mod reward_links;

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set_num};
use crate::lua_api::state::{BattlefieldQueue, BattlefieldStatus, RatedQueue};
use crate::lua_api::state_types::LfdDungeonInfo;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

fn stack_i32(state: &LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    }
}

fn stack_bool(state: &LuaState, index: i32) -> bool {
    matches!(stack_val(state, index), Val::Bool(true))
}

fn is_default_lfd_enabled(d: &LfdDungeonInfo, player_level: i32) -> bool {
    d.dungeon_id > 0
        && !d.is_random
        && !d.is_follower_dungeon
        && in_dungeon_list(d)
        && admits_level(d, player_level)
}

/// The highest slot ID given out, independent of active queues.
fn get_max_battlefield_id(state: &mut LuaState) -> LuaResult<u32> {
    let max_id = borrow_state(state)?.max_battlefield_id;
    state.push(Val::Num(max_id as f64));
    Ok(1)
}

/// Mainline order: status, mapName, teamSize, registeredMatch, suspend, queueType,
/// gameType, role, asGroup. The queue model has no types or role. INFERRED: the team size and
/// the rated flag of a battleground, as on Classic.
fn mainline_battlefield_status(state: &mut LuaState, queue: &BattlefieldQueue) -> Vec<Val> {
    vec![
        create_string(state, queue.status.as_wow_str()),
        create_string(state, &queue.name),
        Val::Num(queue.rated.map_or(0, RatedQueue::arena_team_size).into()),
        Val::Bool(queue.rated.is_some()),
        Val::Bool(queue.suspended),
        Val::Num(0.0),
        Val::Bool(false),
        Val::Bool(true),
        Val::Bool(false),
    ]
}

/// Values 2 to 15 of an empty Classic slot.
/// VERIFIED for Mists; INFERRED for Era, Anniversary and the first seven of Wrath.
const EMPTY_CLASSIC_SLOT: [Val; 14] = [
    Val::Nil,
    Val::Num(0.0),
    Val::Num(0.0),
    Val::Num(0.0),
    Val::Num(0.0),
    Val::Bool(false),
    Val::Bool(false),
    Val::Bool(false),
    Val::Nil,
    Val::Nil,
    Val::Nil,
    Val::Nil,
    Val::Nil,
    Val::Nil,
];

/// Classic order (docs/specs/classic-battleground-queue.md). The queue model has no level
/// range, role, group flag or map texts.
fn classic_battlefield_status(
    state: &mut LuaState,
    queue: &BattlefieldQueue,
    game_type: Option<&str>,
) -> Vec<Val> {
    let mut values = vec![create_string(state, queue.status.as_wow_str())];
    if queue.status == BattlefieldStatus::None {
        values.extend(EMPTY_CLASSIC_SLOT);
        return values;
    }
    let team_size = queue.rated.map_or(0, RatedQueue::arena_team_size);
    let queue_type = if team_size == 0 {
        "BATTLEGROUND"
    } else {
        "ARENA"
    };
    values.extend([
        create_string(state, &queue.name),
        Val::Num(f64::from(queue.instance_id)),
        // levelRangeMin, levelRangeMax
        Val::Num(0.0),
        Val::Num(0.0),
        Val::Num(team_size.into()),
        // registeredMatch, eligibleInQueue
        Val::Bool(queue.rated.is_some()),
        Val::Bool(true),
        // waitingOnOtherActivity
        Val::Bool(queue.suspended),
        create_string(state, queue_type),
        game_type.map_or(Val::Nil, |text| create_string(state, text)),
        // role (UNKNOWN: the native value without a role), asGroup
        Val::Nil,
        Val::Bool(false),
        // shortDescription and longDescription of the map
        Val::Nil,
        Val::Nil,
    ]);
    values
}

/// The callers of Wrath read only this many values.
const WRATH_STATUS_VALUE_COUNT: usize = 7;

/// `GetBattlefieldStatus(index)`. The sim models one queue slot; every other index is empty.
fn get_battlefield_status(state: &mut LuaState) -> LuaResult<u32> {
    let index = match stack_i32(state, 1) {
        Some(index) => index,
        // VERIFIED for Mists, INFERRED for Era and Anniversary.
        None if cfg!(classic_client_api) => {
            return Err(runtime_error("Usage: GetBattlefieldStatus(id)"));
        }
        None => 1,
    };
    let (queue, game_type) = {
        let sim = borrow_state(state)?;
        let queue = &sim.battlefield_queue;
        if queue.index == index && queue.status != BattlefieldStatus::None {
            let record = sim
                .pvp_catalog
                .battlegrounds
                .iter()
                .find(|record| record.name == queue.name);
            (queue.clone(), record.map(|record| record.game_type.clone()))
        } else {
            (BattlefieldQueue::default(), None)
        }
    };
    let mut values = if ACTIVE.shares_retail_12_api() {
        mainline_battlefield_status(state, &queue)
    } else {
        classic_battlefield_status(state, &queue, game_type.as_deref())
    };
    if ACTIVE == ClientProfile::Wrath {
        values.truncate(WRATH_STATUS_VALUE_COUNT);
    }
    let count = values.len() as u32;
    for value in values {
        state.push(value);
    }
    Ok(count)
}

// INFERRED: original PVPHelper.lua:42 converts the remaining milliseconds to seconds.
fn get_battlefield_instance_expiration(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let queue = &sim.battlefield_queue;
    let remaining_ms = if queue.status == BattlefieldStatus::Active {
        queue.time_to_expiration(sim.clock_elapsed()).as_millis()
    } else {
        0
    };
    drop(sim);
    state.push(Val::Num(remaining_ms as f64));
    Ok(1)
}

/// `GetBattlefieldPortExpiration(index)`: whole seconds left to enter the battleground.
/// INFERRED: Wrath BattlefieldFrame.lua:148 prints the value; :283 and
/// Classic/Minimap.lua:424 give it to `SecondsToTime`.
fn get_battlefield_port_expiration(state: &mut LuaState) -> LuaResult<u32> {
    let index = stack_i32(state, 1);
    let sim = borrow_state(state)?;
    let queue = &sim.battlefield_queue;
    let seconds = if queue.status == BattlefieldStatus::Confirm && index == Some(queue.index) {
        queue.time_to_expiration(sim.clock_elapsed()).as_secs()
    } else {
        0
    };
    drop(sim);
    state.push(Val::Num(seconds as f64));
    Ok(1)
}

/// `GetBattlefieldInstanceRunTime()` — retail returns ms since the
/// player entered a battleground instance. The sim doesn't track that,
/// so always 0.
fn get_battlefield_instance_run_time(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

/// `GetWorldPVPQueueStatus(index)` — retail returns 7 values. Only Mists can join a world PvP
/// queue; without one, every index reports the inert queue shape.
#[cfg(not(feature = "client-mists"))]
fn get_world_pvp_queue_status(state: &mut LuaState) -> LuaResult<u32> {
    let status = create_string(state, "none");
    let map_name = create_string(state, "");
    state.push(status); // 1: status
    state.push(map_name); // 2: mapName
    state.push(Val::Num(0.0)); // 3: queueID / battleID
    state.push(Val::Num(0.0)); // 4: expireTime
    state.push(Val::Num(0.0)); // 5: averageWaitTime
    state.push(Val::Num(0.0)); // 6: queuedTime
    state.push(Val::Bool(false)); // 7: suspended
    Ok(7)
}

fn push_dungeon_info(state: &mut LuaState, d: &LfdDungeonInfo) {
    let name = create_string(state, &d.name);
    let texture = create_string(state, &d.texture_filename);
    let description = create_string(state, &d.description);
    let map_name = create_string(state, &d.map_name);
    state.push(name); // 1: name
    state.push(Val::Num(d.type_id as f64)); // 2: typeID
    state.push(Val::Num(d.subtype_id as f64)); // 3: subtypeID
    state.push(Val::Num(d.min_level as f64)); // 4: minLevel
    state.push(Val::Num(d.max_level as f64)); // 5: maxLevel
    state.push(Val::Num(d.rec_level as f64)); // 6: recLevel
    state.push(Val::Num(d.min_rec_level as f64)); // 7: minRecLevel
    state.push(Val::Num(d.max_rec_level as f64)); // 8: maxRecLevel
    state.push(Val::Num(d.expansion_level as f64)); // 9: expansionLevel
    state.push(Val::Num(d.group_id as f64)); // 10: groupID
    state.push(texture); // 11: textureFilename
    state.push(Val::Num(d.difficulty as f64)); // 12: difficulty
    state.push(Val::Num(d.max_players as f64)); // 13: maxPlayers
    state.push(description); // 14: description
    state.push(Val::Bool(d.is_holiday)); // 15: isHoliday
    state.push(Val::Num(0.0)); // 16: bonusRepAmount
    if d.min_players > 1 {
        state.push(Val::Num(d.min_players as f64)); // 17: minPlayers
    } else {
        state.push(Val::Nil); // 17: minPlayers
    }
    state.push(Val::Bool(false)); // 18: isTimewalker
    state.push(map_name); // 19: mapName
    state.push(Val::Num(d.min_gear as f64)); // 20: minGear
    state.push(Val::Bool(d.is_scaling_dungeon)); // 21: isScalingDungeon
}

/// `GetLFGDungeonInfo(dungeonID)` → 21 values from `lfd_dungeons`, or nil.
fn get_lfg_dungeon_info(state: &mut LuaState) -> LuaResult<u32> {
    let dungeon_id = match stack_val(state, 1) {
        Val::Num(n) => n as i32,
        _ => {
            state.push(Val::Nil);
            return Ok(1);
        }
    };
    let dungeon = borrow_state(state)?
        .lfd_dungeons
        .iter()
        .find(|d| d.dungeon_id == dungeon_id)
        .cloned();
    let Some(d) = dungeon else {
        state.push(Val::Nil);
        return Ok(1);
    };
    push_dungeon_info(state, &d);
    Ok(21)
}

/// `GetLFGMode(category[, queueID])` — retail returns `(mode, submode)`.
/// The sim tracks category-level queued state only.
fn get_lfg_mode(state: &mut LuaState) -> LuaResult<u32> {
    let category = stack_i32(state, 1).unwrap_or(0);
    let mode = {
        let sim = borrow_state(state)?;
        let has_proposal = sim
            .lfg_active_proposal
            .as_ref()
            .is_some_and(|proposal| proposal.category == category);
        if has_proposal {
            Some("proposal")
        } else if sim.lfg_active_categories.contains(&category) {
            Some("queued")
        } else {
            None
        }
    };
    match mode {
        Some(mode) => {
            let mode = create_string(state, mode);
            state.push(mode);
        }
        None => state.push(Val::Nil),
    }
    if mode == Some("proposal") {
        let submode = create_string(state, "unaccepted");
        state.push(submode);
    } else {
        state.push(Val::Nil);
    }
    Ok(2)
}

/// `GetLFGDungeonNumEncounters(dungeonID)` → `(numEncounters, numCompleted)`.
fn get_lfg_dungeon_num_encounters(state: &mut LuaState) -> LuaResult<u32> {
    let dungeon_id = stack_i32(state, 1).unwrap_or(0);
    if cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    )) {
        let (total, completed) = supplied_encounter_counts(state, dungeon_id)?;
        state.push(Val::Num(total as f64));
        state.push(Val::Num(completed as f64));
        return Ok(2);
    }
    let known = borrow_state(state)?
        .lfd_dungeons
        .iter()
        .any(|d| d.dungeon_id == dungeon_id && dungeon_id > 0);
    if known {
        state.push(Val::Num(3.0)); // numEncounters
        state.push(Val::Num(0.0)); // numCompleted
    } else {
        state.push(Val::Num(0.0));
        state.push(Val::Num(0.0));
    }
    Ok(2)
}

fn get_lfg_random_cooldown_expiration(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

fn get_lfg_dungeon_encounter_info(state: &mut LuaState) -> LuaResult<u32> {
    if cfg!(feature = "retail-12-1-5") {
        let dungeon_id = stack_i32(state, 1).unwrap_or(0);
        let encounter_index = stack_i32(state, 2).unwrap_or(0);
        return retail_dungeon_encounter(state, dungeon_id, encounter_index);
    }
    if cfg!(feature = "client-wowforever") {
        return forever_dungeon_encounter(state);
    }
    legacy_dungeon_encounter(state)
}

fn legacy_dungeon_encounter(state: &mut LuaState) -> LuaResult<u32> {
    let dungeon_id = stack_i32(state, 1).unwrap_or(0);
    let encounter_index = stack_i32(state, 2).unwrap_or(0);
    let known = borrow_state(state)?
        .lfd_dungeons
        .iter()
        .any(|d| d.dungeon_id == dungeon_id && dungeon_id > 0);
    let encounter_in_range = (1..=3).any(|valid_index| valid_index == encounter_index);
    if !known || !encounter_in_range {
        state.push(Val::Nil);
        return Ok(1);
    }
    let name = format!("Encounter {encounter_index}");
    let name = create_string(state, &name);
    state.push(name);
    state.push(Val::Nil);
    state.push(Val::Bool(false));
    Ok(3)
}

// VERIFIED R88h277/R88h281 (Forever 70707): two numeric arguments;
// missing or non-numeric takes the usage-error raise. Missing dungeon
// and exhausted index rejoins the shared filler, which always publishes
// four values (string-or-nil, opener, boolean, boolean). The filler field
// values are UNKNOWN; only the count and position types are verified.
fn forever_dungeon_encounter(state: &mut LuaState) -> LuaResult<u32> {
    let dungeon_id = stack_i32(state, 1).ok_or_else(|| {
        rilua::runtime_error("Usage: GetLFGDungeonEncounterInfo(dungeonID, encounterIndex)")
    })?;
    let encounter_index = stack_i32(state, 2).ok_or_else(|| {
        rilua::runtime_error("Usage: GetLFGDungeonEncounterInfo(dungeonID, encounterIndex)")
    })?;
    let row = borrow_state(state)?
        .lfg_proposal_encounters
        .get(&dungeon_id)
        .and_then(|rows| {
            encounter_index
                .checked_sub(1)
                .and_then(|slot| rows.get(slot as usize))
        })
        .cloned();
    publish_forever_encounter(state, row)
}

fn publish_forever_encounter(
    state: &mut LuaState,
    row: Option<crate::lua_api::state::LfgProposalEncounter>,
) -> LuaResult<u32> {
    // VERIFIED types only (R88h277); nil name and false flags on the
    // all-zero filler path are INFERRED from the Retail filler shape.
    match row {
        Some(row) => {
            let name = create_string(state, &row.name);
            state.push(name);
            state.push(Val::Nil);
            state.push(Val::Bool(row.killed));
            state.push(Val::Bool(false));
        }
        None => {
            state.push(Val::Nil);
            state.push(Val::Nil);
            state.push(Val::Bool(false));
            state.push(Val::Bool(false));
        }
    }
    Ok(4)
}

fn supplied_encounter_counts(state: &LuaState, dungeon_id: i32) -> LuaResult<(usize, usize)> {
    let sim = borrow_state(state)?;
    let counts = sim
        .lfg_proposal_encounters
        .get(&dungeon_id)
        .map_or((0, 0), |rows| {
            (rows.len(), rows.iter().filter(|row| row.killed).count())
        });
    Ok(counts)
}

// VERIFIED (R88h254): a missing dungeon returns zero values; an exhausted
// index on an existing dungeon returns four explicit nils.
fn retail_dungeon_encounter(state: &mut LuaState, dungeon_id: i32, index: i32) -> LuaResult<u32> {
    if !dungeon_exists(state, dungeon_id)? {
        return Ok(0);
    }
    let row = borrow_state(state)?
        .lfg_proposal_encounters
        .get(&dungeon_id)
        .and_then(|rows| {
            index
                .checked_sub(1)
                .and_then(|slot| rows.get(slot as usize))
        })
        .cloned();
    publish_retail_encounter(state, dungeon_id, index, row)
}

fn dungeon_exists(state: &LuaState, dungeon_id: i32) -> LuaResult<bool> {
    if dungeon_id <= 0 {
        return Ok(false);
    }
    let sim = borrow_state(state)?;
    // Supplied encounter records are valid dungeon inputs even when the
    // dungeon is absent from the seeded lfd_dungeons list (2604 case).
    Ok(sim.lfd_dungeons.iter().any(|d| d.dungeon_id == dungeon_id)
        || sim.lfg_proposal_encounters.contains_key(&dungeon_id))
}

// VERIFIED R88h254: the selected row's fourth result tests the current mask;
// the supplied row bit is independent of the killed flag. Absent masks start at zero.
fn encounter_mask_bit(state: &LuaState, dungeon_id: i32, index: i32) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    let selected = sim
        .lfg_encounter_masks
        .get(&dungeon_id)
        .and_then(|(mask, bits)| {
            index
                .checked_sub(1)
                .and_then(|slot| bits.get(slot as usize))
                .map(|bit| mask & bit != 0)
        });
    Ok(selected.unwrap_or(false))
}

fn publish_retail_encounter(
    state: &mut LuaState,
    dungeon_id: i32,
    index: i32,
    row: Option<crate::lua_api::state::LfgProposalEncounter>,
) -> LuaResult<u32> {
    let Some(row) = row else {
        for _ in 0..4 {
            state.push(Val::Nil);
        }
        return Ok(4);
    };
    let selected = encounter_mask_bit(state, dungeon_id, index)?;
    let name = create_string(state, &row.name);
    state.push(name);
    state.push(Val::Nil);
    state.push(Val::Bool(row.killed));
    state.push(Val::Bool(selected));
    Ok(4)
}

/// `GetLFDChoiceOrder()` → array of dungeon IDs in seeded order.
/// A client with all finder rows lists only the headers and their dungeons.
fn get_lfd_choice_order(state: &mut LuaState) -> LuaResult<u32> {
    let ids = borrow_state(state)?
        .lfd_dungeons
        .iter()
        .filter(|d| in_dungeon_list(d))
        .map(|d| d.dungeon_id)
        .collect::<Vec<_>>();
    let result = create_table(state);
    if let Val::Table(table_ref) = result {
        for (index, id) in ids.iter().enumerate() {
            if let Some(table) = state.gc.tables.get_mut(table_ref) {
                let _ = table.raw_set(
                    Val::Num(index as f64 + 1.0),
                    Val::Num(*id as f64),
                    &state.gc.string_arena,
                );
            }
        }
        state.gc.barrier_back(table_ref);
    }
    state.push(result);
    Ok(1)
}

/// `LFG_SUBTYPEID_SCENARIO` and `LFG_SUBTYPEID_FLEXRAID`.
const SCENARIO_SUBTYPE: i32 = 4;
const FLEX_RAID_SUBTYPE: i32 = 5;

/// The random queues of the Dungeon Finder; the Scenario Finder has its own list.
fn random_dungeons(sim: &crate::lua_api::state::SimState) -> impl Iterator<Item = &LfdDungeonInfo> {
    sim.lfd_dungeons
        .iter()
        .filter(|d| d.is_random && d.subtype_id != SCENARIO_SUBTYPE)
}

/// Mists has the whole client table: raids, scenarios and dungeons of all levels.
const HAS_ALL_FINDER_ROWS: bool = matches!(ACTIVE, ClientProfile::Mists);

/// With all rows, a header or a dungeon below a header.
fn in_dungeon_list(dungeon: &LfdDungeonInfo) -> bool {
    !HAS_ALL_FINDER_ROWS || dungeon.group_id < 0
}

fn admits_level(dungeon: &LfdDungeonInfo, level: i32) -> bool {
    (dungeon.min_level..=dungeon.max_level).contains(&level)
}

/// `GetNumRandomDungeons()` → count of the random dungeon queues.
fn get_num_random_dungeons(state: &mut LuaState) -> LuaResult<u32> {
    let count = random_dungeons(&*borrow_state(state)?).count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// `GetLFGRandomDungeonInfo(index)` → `(id, name)` for 1-based random subset index.
fn get_lfg_random_dungeon_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = stack_i32(state, 1).unwrap_or(1) as usize;
    let found = random_dungeons(&*borrow_state(state)?)
        .nth(index.saturating_sub(1))
        .map(|d| (d.dungeon_id, d.name.clone()));
    let Some((id, name)) = found else {
        state.push(Val::Nil);
        return Ok(1);
    };
    state.push(Val::Num(id as f64));
    let name_val = create_string(state, &name);
    state.push(name_val);
    Ok(2)
}

fn raid_finder_dungeons(
    sim: &crate::lua_api::state::SimState,
) -> impl Iterator<Item = &LfdDungeonInfo> {
    sim.lfd_dungeons
        .iter()
        .filter(|d| d.max_players > 5 && d.subtype_id != FLEX_RAID_SUBTYPE)
}

/// `GetNumRFDungeons()` → count of raid-finder entries.
fn get_num_rf_dungeons(state: &mut LuaState) -> LuaResult<u32> {
    let count = {
        let sim = borrow_state(state)?;
        raid_finder_dungeons(&sim).count()
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// `GetRFDungeonInfo(index)` → `(id, name, typeID, ...)` for a 1-based RF
/// dropdown entry. It mirrors `GetLFGDungeonInfo` with the dungeon id prepended
/// and a nil mapID in slot 23, matching the fields RaidFinder.lua reads.
fn get_rf_dungeon_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = stack_i32(state, 1).unwrap_or(1) as usize;
    let dungeon = {
        let sim = borrow_state(state)?;
        raid_finder_dungeons(&sim)
            .nth(index.saturating_sub(1))
            .cloned()
    };
    let Some(dungeon) = dungeon else {
        state.push(Val::Nil);
        return Ok(1);
    };

    state.push(Val::Num(dungeon.dungeon_id as f64));
    push_dungeon_info(state, &dungeon);
    state.push(Val::Nil);
    Ok(23)
}

/// `GetRandomDungeonBestChoice()` → eligible Retail choice, legacy first row elsewhere.
fn get_random_dungeon_best_choice(state: &mut LuaState) -> LuaResult<u32> {
    let found = {
        let sim = borrow_state(state)?;
        let mut random = random_dungeons(&sim);
        if cfg!(feature = "retail-12-1-5") || HAS_ALL_FINDER_ROWS {
            // INFERRED: prefer the most advanced eligible queue in the supplied catalog.
            random
                .filter(|d| admits_level(d, sim.player.level))
                .max_by_key(|d| (d.expansion_level, d.min_level, d.difficulty))
                .map(|d| d.dungeon_id)
        } else {
            random.next().map(|d| d.dungeon_id)
        }
    };
    state.push(found.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

/// `GetLFDLockPlayerCount()` → number of party members for which lock info
/// would be reported. The sim has no LFD locks, so 0.
fn get_lfd_lock_player_count(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

/// INFERRED: project supplied header state onto header and child IDs.
fn get_lfd_choice_collapse_state(state: &mut LuaState) -> LuaResult<u32> {
    let entries = {
        let sim = borrow_state(state)?;
        sim.lfd_dungeons
            .iter()
            .filter_map(|d| {
                let header = if d.dungeon_id < 0 {
                    d.dungeon_id
                } else {
                    d.group_id
                };
                sim.lfd_collapsed_headers
                    .get(&header)
                    .map(|value| (d.dungeon_id, *value))
            })
            .collect::<Vec<_>>()
    };
    let result = create_table(state);
    if let Val::Table(table_ref) = result {
        for (id, collapsed) in entries {
            table_set_num(state, table_ref, f64::from(id), Val::Bool(collapsed));
        }
    }
    state.push(result);
    Ok(1)
}

#[cfg(any(group_finder_api, feature = "client-wrath"))]
pub(crate) fn set_lfg_header_collapsed(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let collapsed = bool::from_stack(state, 2)?;
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    if id < 0 && sim.lfd_dungeons.iter().any(|row| row.dungeon_id == id) {
        sim.lfd_collapsed_headers.insert(id, collapsed);
    }
    Ok(0)
}

#[cfg(group_finder_api)]
fn get_num_dungeon_for_random_slot(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let count = borrow_state(state)?
        .lfd_random_members
        .get(&id)
        .map_or(0, Vec::len);
    state.push(Val::Num(count as f64));
    Ok(1)
}

#[cfg(group_finder_api)]
fn get_dungeon_for_random_slot(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let index = u32::from_stack(state, 2)?;
    let member = index.checked_sub(1).and_then(|i| {
        borrow_state(state)
            .ok()?
            .lfd_random_members
            .get(&id)?
            .get(i as usize)
            .copied()
    });
    state.push(member.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

#[cfg(group_finder_api)]
pub(crate) fn set_lfd_dungeon_header(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let header = i32::from_stack(state, 2)?;
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    if header >= 0 || !sim.lfd_dungeons.iter().any(|row| row.dungeon_id == header) {
        return Err(rilua::runtime_error("unknown LFD header"));
    }
    let row = sim
        .lfd_dungeons
        .iter_mut()
        .find(|row| row.dungeon_id == id && id > 0)
        .ok_or_else(|| rilua::runtime_error("unknown LFD dungeon"))?;
    row.group_id = header;
    Ok(0)
}

#[cfg(group_finder_api)]
pub(crate) fn set_lfd_random_members(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let mut members = Vec::new();
    for arg in 2..=state.top as i32 - state.base as i32 {
        members.push(i32::from_stack(state, arg)?);
    }
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    if !sim
        .lfd_dungeons
        .iter()
        .any(|row| row.dungeon_id == id && row.is_random)
        || members.iter().any(|id| {
            !sim.lfd_dungeons
                .iter()
                .any(|row| row.dungeon_id == *id && *id > 0 && !row.is_random)
        })
    {
        return Err(rilua::runtime_error("unknown LFD random slot or member"));
    }
    sim.lfd_random_members.insert(id, members);
    Ok(0)
}

#[cfg(group_finder_api)]
fn register_lfd_header_members(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "SetLFGHeaderCollapsed", set_lfg_header_collapsed)?;
    LuaApiMut::register_function(
        lua,
        "GetNumDungeonForRandomSlot",
        get_num_dungeon_for_random_slot,
    )?;
    LuaApiMut::register_function(lua, "GetDungeonForRandomSlot", get_dungeon_for_random_slot)?;
    Ok(())
}

/// `GetLFDChoiceEnabledState(t?)` → table mapping dungeonID → checkbox
/// state. Fresh characters start with joinable non-follower specific
/// dungeons checked, matching the LFD panel's queueable default state.
fn get_lfd_choice_enabled_state(state: &mut LuaState) -> LuaResult<u32> {
    let entries = {
        let sim = borrow_state(state)?;
        let player_level = sim.player.level;
        sim.lfd_dungeons
            .iter()
            .filter_map(|d| {
                let enabled = sim
                    .lfd_enabled_dungeons
                    .get(&d.dungeon_id)
                    .copied()
                    .unwrap_or_else(|| is_default_lfd_enabled(d, player_level));
                enabled.then_some(d.dungeon_id)
            })
            .collect::<Vec<_>>()
    };
    let result = create_table(state);
    if let Val::Table(table_ref) = result {
        for id in entries {
            if let Some(table) = state.gc.tables.get_mut(table_ref) {
                let _ = table.raw_set(Val::Num(id as f64), Val::Bool(true), &state.gc.string_arena);
            }
        }
        state.gc.barrier_back(table_ref);
    }
    state.push(result);
    Ok(1)
}

/// `GetLFGLockList()` → table mapping dungeonID → `{lfgID, reason}` for
/// locked dungeons. The sim has no server-side lock data, so this returns
/// an empty table. `LFGList_DefaultFilterFunction` returns `false` when
/// this list is nil — that's why an empty list (rather than nil) is
/// required for the dungeon list to populate.
pub(crate) fn get_lfg_lock_list(state: &mut LuaState) -> LuaResult<u32> {
    let result = create_table(state);
    state.push(result);
    Ok(1)
}

/// `GetBestRFChoice()` → first seeded raid-finder dungeon id, or nil.
/// Called from `RaidFinderFrame_OnEvent` when `LFG_LOCK_INFO_RECEIVED` fires.
fn get_best_rf_choice(state: &mut LuaState) -> LuaResult<u32> {
    let found = borrow_state(state).map(|sim| {
        raid_finder_dungeons(&sim)
            .next()
            .map(|dungeon| dungeon.dungeon_id)
    })?;
    match found {
        Some(id) => state.push(Val::Num(id as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

/// `GetRandomScenarioBestChoice()` → scenarioID or nil. The sim has no
/// scenario data. Called transitively from `RaidFinderFrame_OnEvent`
/// via `ScenarioFinder_Shared`.
fn get_random_scenario_best_choice(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    Ok(1)
}

/// Keep catalog order and the supplied specific/random distinction. Other
/// profiles retain their existing empty scenario surface.
fn scenario_dungeons(
    sim: &crate::lua_api::state::SimState,
    random: bool,
) -> impl Iterator<Item = &LfdDungeonInfo> {
    let modeled_profile = matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    );
    sim.lfd_dungeons.iter().filter(move |dungeon| {
        modeled_profile && dungeon.subtype_id == SCENARIO_SUBTYPE && dungeon.is_random == random
    })
}

fn get_scenarios_choice_order(state: &mut LuaState) -> LuaResult<u32> {
    let ids: Vec<_> = {
        let sim = borrow_state(state)?;
        scenario_dungeons(&sim, false)
            .map(|dungeon| dungeon.dungeon_id)
            .collect()
    };
    let result = create_table(state);
    if let Val::Table(table_ref) = result {
        for (index, id) in ids.into_iter().enumerate() {
            crate::lua_api::methods::table_set_num(
                state,
                table_ref,
                (index + 1) as f64,
                Val::Num(id as f64),
            );
        }
    }
    state.push(result);
    Ok(1)
}

fn get_num_random_scenarios(state: &mut LuaState) -> LuaResult<u32> {
    let count = {
        let sim = borrow_state(state)?;
        scenario_dungeons(&sim, true).count()
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_random_scenario_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_i32(state, 1).and_then(|index| index.checked_sub(1)) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let dungeon = {
        let sim = borrow_state(state)?;
        scenario_dungeons(&sim, true).nth(index as usize).cloned()
    };
    let Some(dungeon) = dungeon else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let name = create_string(state, &dungeon.name);
    state.push(Val::Num(dungeon.dungeon_id as f64));
    state.push(name);
    state.push(Val::Num(dungeon.type_id as f64));
    state.push(Val::Num(dungeon.subtype_id as f64));
    state.push(Val::Num(dungeon.min_level as f64));
    state.push(Val::Num(dungeon.max_level as f64));
    Ok(6)
}

/// INFERRED Retail GroupFinder/Shared/LFGFrame.lua:1253,1312-1319.
/// Ordinary item/currency count comes from the existing host reward snapshot.
fn get_lfg_dungeon_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let reward = stack_i32(state, 1)
        .and_then(|id| reward_group(state, id))
        .unwrap_or_default();
    state.push(Val::Bool(reward.done_today));
    state.push(Val::Num(reward.money_amount as f64));
    state.push(Val::Num(reward.money_variance as f64));
    state.push(Val::Num(f64::from(reward.experience_gained)));
    state.push(Val::Num(f64::from(reward.experience_variance)));
    state.push(Val::Num(reward.rewards.len() as f64));
    state.push(
        reward
            .spell_id
            .map_or(Val::Nil, |id| Val::Num(f64::from(id))),
    );
    Ok(7)
}

fn reward_group(state: &LuaState, id: i32) -> Option<crate::lua_api::state::LfgTooltipRewardGroup> {
    let sim = borrow_state(state).ok()?;
    if !sim.lfg_tooltip_rewards_ready {
        return None;
    }
    let dungeon = sim.lfd_dungeons.iter().find(|row| row.dungeon_id == id)?;
    sim.lfg_tooltip_reward_groups
        .iter()
        .find(|row| row.dungeon_id == id && row.dungeon_type_id == dungeon.type_id)
        .cloned()
}

#[cfg(group_finder_api)]
fn get_lfg_dungeon_reward_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let index = i32::from_stack(state, 2)?;
    let Some(reward) = reward_group(state, id).and_then(|group| {
        let offset = usize::try_from(index.checked_sub(1)?).ok()?;
        group.rewards.get(offset).cloned()
    }) else {
        return Ok(0);
    };
    push_reward_info(state, &reward)
}

#[cfg(group_finder_api)]
fn push_reward_info(
    state: &mut LuaState,
    reward: &crate::lua_api::state::LfgTooltipReward,
) -> LuaResult<u32> {
    let Some((name, icon, quality, kind)) = reward_display(&*borrow_state(state)?, reward) else {
        return Ok(0);
    };
    let name = crate::lua_api::methods::create_string(state, name);
    let kind = crate::lua_api::methods::create_string(state, kind);
    state.push(name);
    state.push(Val::Num(f64::from(icon)));
    state.push(Val::Num(f64::from(reward.quantity)));
    state.push(Val::Bool(false));
    state.push(kind);
    state.push(Val::Num(f64::from(reward.reward_id)));
    state.push(Val::Num(f64::from(quality)));
    Ok(7)
}

#[cfg(group_finder_api)]
type RewardDisplay = (&'static str, u32, i32, &'static str);

#[cfg(group_finder_api)]
fn reward_display(
    sim: &crate::lua_api::SimState,
    reward: &crate::lua_api::state::LfgTooltipReward,
) -> Option<RewardDisplay> {
    if reward.is_currency {
        let row = super::currency_data::get_currency_by_id(reward.reward_id as i32)?;
        Some((row.name, row.icon_file_id, row.quality, "currency"))
    } else {
        let row = sim.item_info(reward.reward_id)?;
        Some((
            row.name,
            row.icon_file_data_id,
            i32::from(row.quality),
            "item",
        ))
    }
}

/// `GetLFGDungeonRewardCapInfo(dungeonID)` → 11 values describing the
/// currency cap that limits repeated rewards. The sim has no cap data, so
/// return the full nil shape; Blizzard exits early when currencyID is nil.
fn get_lfg_dungeon_reward_cap_info(state: &mut LuaState) -> LuaResult<u32> {
    for _ in 0..11 {
        state.push(Val::Nil);
    }
    Ok(11)
}

/// `DungeonAppearsInRandomLFD(dungeonID)` returns the LFG category id when
/// the dungeon is represented in the random/specific LFD pool. Blizzard's
/// Adventure Journal path uses this as the gate for selecting a dungeon by id. A client without
/// a random queue has no such dungeon.
fn dungeon_appears_in_random_lfd(state: &mut LuaState) -> LuaResult<u32> {
    let Some(dungeon_id) = stack_i32(state, 1) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let appears = {
        let sim = borrow_state(state)?;
        let rows = &sim.lfd_dungeons;
        rows.iter().any(|d| d.is_random)
            && rows
                .iter()
                .any(|d| d.dungeon_id == dungeon_id && dungeon_id > 0)
    };
    if appears {
        state.push(Val::Num(1.0)); // LE_LFG_CATEGORY_LFD
    } else {
        state.push(Val::Nil);
    }
    Ok(1)
}

/// `GetLFDLockInfo(dungeonID, partyIndex)` — retail returns 6 values
/// describing a player's lock on a dungeon. The sim has no locks, so
/// every call reports all-nil.
fn get_lfd_lock_info(state: &mut LuaState) -> LuaResult<u32> {
    for _ in 0..6 {
        state.push(Val::Nil);
    }
    Ok(6)
}

/// `GetLFDRoleLockInfo(dungeonID, roleID)` → array of `{reason_id,
/// sub_reason, reason_string}` rows. No role restrictions in the sim,
/// so an empty table is the inert shape Blizzard UI expects.
fn get_lfd_role_lock_info(state: &mut LuaState) -> LuaResult<u32> {
    let result = create_table(state);
    state.push(result);
    Ok(1)
}

/// `IsLFGDungeonJoinable(dungeonID)` →
/// `(isAvailableForAll, isAvailableForPlayer, hideIfNotJoinable, totalGroupSizeRequired)`.
///
/// Computed from `lfd_dungeons` + `player.level`. Unknown ids return
/// `(false, false, true, 0)` so callers that gate on `hideIfNotJoinable`
/// drop them. Headers (negative ids) participate the same way as dungeons —
/// `GetLFDChoiceOrder` includes them and the UI iterates the same level check.
fn is_lfg_dungeon_joinable(state: &mut LuaState) -> LuaResult<u32> {
    let dungeon_id = match stack_val(state, 1) {
        Val::Num(n) => n as i32,
        _ => {
            state.push(Val::Bool(false));
            state.push(Val::Bool(false));
            state.push(Val::Bool(true));
            state.push(Val::Num(0.0));
            return Ok(4);
        }
    };
    let (available_for_all, available_for_player, total_group_size) = {
        let sim = borrow_state(state)?;
        let player_level = sim.player.level;
        match sim.lfd_dungeons.iter().find(|d| d.dungeon_id == dungeon_id) {
            Some(d) => {
                let in_range = admits_level(d, player_level);
                // INFERRED: a queue of another level is hidden, not disabled.
                (in_range || !HAS_ALL_FINDER_ROWS, in_range, d.max_players)
            }
            None => (false, false, 0),
        }
    };
    state.push(Val::Bool(available_for_all));
    state.push(Val::Bool(available_for_player));
    state.push(Val::Bool(!available_for_all)); // hideIfNotJoinable: only true for unknown ids
    state.push(Val::Num(total_group_size as f64));
    Ok(4)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_battlefield_queue_globals(lua)?;
    register_lfg_globals(lua)?;
    Ok(())
}

fn register_lfg_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_lfd_info_globals(lua)?;
    register_lfd_state_globals(lua)?;
    crate::c_api::c_lfg_info::register_party_identity_globals(lua)?;
    #[cfg(group_finder_api)]
    crate::c_api::c_lfg_info::register_party_slot_globals(lua)?;
    Ok(())
}

fn get_battlefield_time_waited(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let waited = {
        let sim = borrow_state(state)?;
        let queue = &sim.battlefield_queue;
        if queue.index == index && queue.status == BattlefieldStatus::Queued {
            queue.queued_at.map_or(0, |start| {
                sim.clock_elapsed().saturating_sub(start).as_millis()
            })
        } else {
            0
        }
    };
    state.push(Val::Num(waited as f64));
    Ok(1)
}

fn get_battlefield_estimated_wait_time(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let wait = {
        let sim = borrow_state(state)?;
        let queue = &sim.battlefield_queue;
        if queue.index == index && queue.status == BattlefieldStatus::Queued {
            queue.estimated_wait_ms
        } else {
            0
        }
    };
    state.push(Val::Num(wait.into()));
    Ok(1)
}

fn register_battlefield_queue_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    // VERIFIED: patch 4.3.0 added this function, and no Wrath file calls it.
    if ACTIVE != ClientProfile::Wrath {
        LuaApiMut::register_function(lua, "GetMaxBattlefieldID", get_max_battlefield_id)?;
    }
    LuaApiMut::register_function(lua, "GetBattlefieldWinner", get_battlefield_winner)?;
    // VERIFIED: the results panels and Classic/PVPHelper.lua:123 read the remaining milliseconds.
    LuaApiMut::register_function(
        lua,
        "GetBattlefieldInstanceExpiration",
        get_battlefield_instance_expiration,
    )?;
    // VERIFIED: the wowless lists of the six other clients have it; Wrath files call it.
    LuaApiMut::register_function(
        lua,
        "GetBattlefieldPortExpiration",
        get_battlefield_port_expiration,
    )?;
    LuaApiMut::register_function(lua, "GetBattlefieldStatus", get_battlefield_status)?;
    register_battlefield_observation_globals(lua)?;
    LuaApiMut::register_function(
        lua,
        "GetBattlefieldInstanceRunTime",
        get_battlefield_instance_run_time,
    )?;
    #[cfg(not(feature = "client-mists"))]
    LuaApiMut::register_function(lua, "GetWorldPVPQueueStatus", get_world_pvp_queue_status)?;
    Ok(())
}

fn register_battlefield_observation_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(
        lua,
        "GetNumBattlefieldFlagPositions",
        crate::c_api::c_pvp::match_observations::flag_count,
    )?;
    LuaApiMut::register_function(lua, "GetBattlefieldTimeWaited", get_battlefield_time_waited)?;
    LuaApiMut::register_function(
        lua,
        "GetBattlefieldEstimatedWaitTime",
        get_battlefield_estimated_wait_time,
    )?;
    Ok(())
}

// INFERRED: undeclared in the pinned generated documentation; both original
// Mainline/BattlegroundChatFilters.lua:173 consumers distinguish nil from a winner.
fn get_battlefield_winner(state: &mut LuaState) -> LuaResult<u32> {
    let winner = borrow_state(state)?.pvp_match_winner;
    state.push(winner.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

fn register_lfd_info_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_lfd_dungeon_info_globals(lua)?;
    register_lfd_choice_globals(lua)?;
    #[cfg(group_finder_api)]
    register_lfd_header_members(lua)?;
    register_lfg_reward_globals(lua)?;
    LuaApiMut::register_function(lua, "IsLFGDungeonJoinable", is_lfg_dungeon_joinable)?;
    Ok(())
}

fn register_lfd_dungeon_info_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetLFGDungeonInfo", get_lfg_dungeon_info)?;
    LuaApiMut::register_function(lua, "GetLFGMode", get_lfg_mode)?;
    LuaApiMut::register_function(
        lua,
        "GetLFGDungeonNumEncounters",
        get_lfg_dungeon_num_encounters,
    )?;
    LuaApiMut::register_function(
        lua,
        "GetLFGRandomCooldownExpiration",
        get_lfg_random_cooldown_expiration,
    )?;
    LuaApiMut::register_function(
        lua,
        "GetLFGDungeonEncounterInfo",
        get_lfg_dungeon_encounter_info,
    )?;
    Ok(())
}

fn register_lfd_choice_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetLFDChoiceOrder", get_lfd_choice_order)?;
    LuaApiMut::register_function(lua, "GetNumRandomDungeons", get_num_random_dungeons)?;
    LuaApiMut::register_function(lua, "GetLFGRandomDungeonInfo", get_lfg_random_dungeon_info)?;
    LuaApiMut::register_function(lua, "GetNumRFDungeons", get_num_rf_dungeons)?;
    LuaApiMut::register_function(lua, "GetRFDungeonInfo", get_rf_dungeon_info)?;
    LuaApiMut::register_function(
        lua,
        "GetRandomDungeonBestChoice",
        get_random_dungeon_best_choice,
    )?;
    Ok(())
}

fn register_lfg_reward_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetLFGDungeonRewards", get_lfg_dungeon_rewards)?;
    #[cfg(group_finder_api)]
    {
        super::real::lfd_role_shortage::register(lua)?;
        super::real::lfg_completion::register(lua)?;
        LuaApiMut::register_function(lua, "GetLFGDungeonRewardInfo", get_lfg_dungeon_reward_info)?;
        reward_links::register(lua)?;
    }
    LuaApiMut::register_function(
        lua,
        "GetLFGDungeonRewardCapInfo",
        get_lfg_dungeon_reward_cap_info,
    )?;
    LuaApiMut::register_function(
        lua,
        "DungeonAppearsInRandomLFD",
        dungeon_appears_in_random_lfd,
    )?;
    Ok(())
}

fn register_lfd_state_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetLFDLockPlayerCount", get_lfd_lock_player_count)?;
    LuaApiMut::register_function(lua, "GetLFDLockInfo", get_lfd_lock_info)?;
    LuaApiMut::register_function(lua, "GetLFDRoleLockInfo", get_lfd_role_lock_info)?;
    LuaApiMut::register_function(
        lua,
        "GetLFDChoiceCollapseState",
        get_lfd_choice_collapse_state,
    )?;
    LuaApiMut::register_function(
        lua,
        "GetLFDChoiceEnabledState",
        get_lfd_choice_enabled_state,
    )?;
    register_lfg_queue_state_globals(lua)?;
    LuaApiMut::register_function(lua, "GetLFGRoles", queue::get_lfg_roles)?;
    LuaApiMut::register_function(lua, "SetLFGRoles", queue::set_lfg_roles)?;
    LuaApiMut::register_function(lua, "GetLFGLockList", get_lfg_lock_list)?;
    LuaApiMut::register_function(lua, "GetBestRFChoice", get_best_rf_choice)?;
    LuaApiMut::register_function(
        lua,
        "GetRandomScenarioBestChoice",
        get_random_scenario_best_choice,
    )?;
    LuaApiMut::register_function(lua, "GetScenariosChoiceOrder", get_scenarios_choice_order)?;
    LuaApiMut::register_function(lua, "GetNumRandomScenarios", get_num_random_scenarios)?;
    LuaApiMut::register_function(lua, "GetRandomScenarioInfo", get_random_scenario_info)?;
    Ok(())
}

fn register_lfg_queue_state_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "SetLFGDungeonEnabled", queue::set_lfg_dungeon_enabled)?;
    LuaApiMut::register_function(lua, "ClearAllLFGDungeons", queue::clear_all_lfg_dungeons)?;
    LuaApiMut::register_function(lua, "SetLFGDungeon", queue::set_lfg_dungeon)?;
    LuaApiMut::register_function(lua, "JoinLFG", queue::join_lfg)?;
    #[cfg(group_finder_api)]
    LuaApiMut::register_function(lua, "JoinSingleLFG", queue::join_single_lfg)?;
    #[cfg(group_finder_api)]
    LuaApiMut::register_function(lua, "LeaveSingleLFG", queue::leave_single_lfg)?;
    LuaApiMut::register_function(lua, "LeaveLFG", queue::leave_lfg)?;
    LuaApiMut::register_function(lua, "GetLFGInfoServer", queue::get_lfg_info_server)?;
    LuaApiMut::register_function(lua, "GetLFGQueuedList", queue::get_lfg_queued_list)?;
    LuaApiMut::register_function(lua, "GetLFGQueueStats", queue::get_lfg_queue_stats)?;
    register_lfg_proposal_globals(lua)?;
    Ok(())
}

fn register_lfg_proposal_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetLFGProposal", queue::get_lfg_proposal)?;
    LuaApiMut::register_function(lua, "GetLFGProposalMember", queue::get_lfg_proposal_member)?;
    LuaApiMut::register_function(
        lua,
        "GetLFGProposalEncounter",
        queue::get_lfg_proposal_encounter,
    )?;
    LuaApiMut::register_function(lua, "AcceptProposal", queue::accept_proposal)?;
    LuaApiMut::register_function(lua, "RejectProposal", queue::reject_proposal)?;
    Ok(())
}

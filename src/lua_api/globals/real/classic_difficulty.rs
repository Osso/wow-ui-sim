//! Dungeon and raid difficulty selection of Mists, Era and Anniversary.
//!
//! VERIFIED for Mists (clean room answer 112) and INFERRED for Era and Anniversary, whose
//! vendor unit menus call the same functions. The simulator is also the server: it accepts a
//! valid request at once.

use super::difficulty_info::{Difficulty, default_raid_difficulty_id, difficulty_argument};
use crate::lua_api::globals::channel_verbs::publish_system_line;
use crate::lua_api::globals::group_queries::relationships::is_group_leader;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{Lua, LuaApiMut, LuaResult, Val};

const DUNGEON_NORMAL: i32 = 1;

#[derive(Clone, Copy, PartialEq)]
enum Selection {
    Dungeon,
    Raid,
    LegacyRaid,
}

impl Selection {
    fn value(self, sim: &SimState) -> i32 {
        let selected = match self {
            Self::Dungeon => sim.world.selected_dungeon_difficulty,
            Self::Raid => sim.world.selected_raid_difficulty,
            Self::LegacyRaid => sim.world.selected_legacy_raid_difficulty,
        };
        selected.unwrap_or(self.initial())
    }

    fn slot(self, sim: &mut SimState) -> &mut Option<i32> {
        match self {
            Self::Dungeon => &mut sim.world.selected_dungeon_difficulty,
            Self::Raid => &mut sim.world.selected_raid_difficulty,
            Self::LegacyRaid => &mut sim.world.selected_legacy_raid_difficulty,
        }
    }

    /// The value of a new character.
    fn initial(self) -> i32 {
        match self {
            Self::Dungeon => DUNGEON_NORMAL,
            Self::Raid => default_raid_difficulty_id(),
            Self::LegacyRaid => 0,
        }
    }

    /// The client does not test the instance type of a dungeon request.
    fn accepts(self, row: &Difficulty) -> bool {
        row.is_user_selectable() && (self == Self::Dungeon || row.is_raid())
    }

    /// The chat line of a changed value; a legacy change prints none.
    fn changed_line(self) -> Option<&'static str> {
        match self {
            Self::Dungeon => Some("ERR_DUNGEON_DIFFICULTY_CHANGED_S"),
            Self::Raid => Some("ERR_RAID_DIFFICULTY_CHANGED_S"),
            Self::LegacyRaid => None,
        }
    }
}

pub(crate) fn register_all(lua: &mut Lua) -> LuaResult<()> {
    super::difficulty_info::register_all(lua)?;
    LuaApiMut::register_function(lua, "GetBaseDifficultyID", get_base_difficulty)?;
    LuaApiMut::register_function(lua, "GetDungeonDifficultyID", get_dungeon_difficulty)?;
    LuaApiMut::register_function(lua, "GetRaidDifficultyID", get_raid_difficulty)?;
    LuaApiMut::register_function(lua, "GetLegacyRaidDifficultyID", get_legacy_raid_difficulty)?;
    LuaApiMut::register_function(lua, "SetDungeonDifficultyID", set_dungeon_difficulty)?;
    LuaApiMut::register_function(lua, "SetRaidDifficultyID", set_raid_difficulty)?;
    LuaApiMut::register_function(lua, "SetLegacyRaidDifficultyID", set_legacy_raid_difficulty)?;
    LuaApiMut::register_function(lua, "ResetInstances", reset_instances)
}

fn get_base_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    let id = match i32::from_stack(state, 1)? {
        233 => 16,
        id => id,
    };
    state.push(Val::Num(f64::from(id)));
    Ok(1)
}

fn get_dungeon_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    push_selected(state, Selection::Dungeon)
}

fn get_raid_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    push_selected(state, Selection::Raid)
}

fn get_legacy_raid_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    push_selected(state, Selection::LegacyRaid)
}

fn set_dungeon_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    request_difficulty(state, Selection::Dungeon)
}

fn set_raid_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    request_difficulty(state, Selection::Raid)
}

fn set_legacy_raid_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    request_difficulty(state, Selection::LegacyRaid)
}

fn push_selected(state: &mut LuaState, selection: Selection) -> LuaResult<u32> {
    let id = selection.value(&*borrow_state(state)?);
    state.push(Val::Num(f64::from(id)));
    Ok(1)
}

fn request_difficulty(state: &mut LuaState, selection: Selection) -> LuaResult<u32> {
    let Some(row) = difficulty_argument(state)?.filter(|row| selection.accepts(row)) else {
        return Ok(0);
    };
    if follows_a_leader(&*borrow_state(state)?) {
        publish_system_line(state, "ERR_NOT_LEADER", None)?;
        return Ok(0);
    }
    let changed = answer_request(&mut *borrow_state_mut(state)?, selection, row.id);
    if let Some(line) = selection.changed_line().filter(|_| changed) {
        publish_system_line(state, line, Some(&row.name))?;
    }
    Ok(0)
}

fn follows_a_leader(sim: &SimState) -> bool {
    sim.party_group_active && !sim.party_members.is_empty() && !is_group_leader(sim, "player")
}

/// The server's part. INFERRED: it refuses a change inside an instance.
fn answer_request(sim: &mut SimState, selection: Selection, id: i32) -> bool {
    if sim.world.in_instance || selection.value(sim) == id {
        return false;
    }
    *selection.slot(sim) = Some(id);
    true
}

/// The client sends the request without a check. INFERRED: the server refuses it inside an
/// instance and from a group member who is not the leader.
fn reset_instances(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    if !sim.world.in_instance && !follows_a_leader(&sim) {
        sim.world.instance_reset_requests += 1;
    }
    Ok(0)
}

//! Dungeon and raid difficulty selection of all clients but Wrath.
//! Contract: `docs/specs/difficulty-selection.md`.
//!
//! VERIFIED for Mists (clean room answer 112) and for Retail, PTR and Forever (answer 540); INFERRED
//! for Era and Anniversary, whose vendor unit menus call the same functions. The simulator is also
//! the server: it answers a valid request at once.

use crate::lua_api::globals::channel_verbs::publish_system_line;
use crate::lua_api::globals::group_queries::relationships::is_group_leader;
#[cfg(modern_retail_api)]
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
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
        selected
            .or_else(|| self.of_instance(sim))
            .unwrap_or_else(|| self.initial())
    }

    fn slot(self, sim: &mut SimState) -> &mut Option<i32> {
        match self {
            Self::Dungeon => &mut sim.world.selected_dungeon_difficulty,
            Self::Raid => &mut sim.world.selected_raid_difficulty,
            Self::LegacyRaid => &mut sim.world.selected_legacy_raid_difficulty,
        }
    }

    /// INFERRED (R88g9, native evidence pending): without a selection, the modern clients show the
    /// difficulty of the current instance.
    fn of_instance(self, sim: &SimState) -> Option<i32> {
        let current = sim.world.instance_difficulty;
        (cfg!(modern_retail_api) && self != Self::LegacyRaid && current > 0).then_some(current)
    }

    /// The value of a new character.
    #[cfg(classic_client_api)]
    fn initial(self) -> i32 {
        match self {
            Self::Dungeon => DUNGEON_NORMAL,
            Self::Raid => super::difficulty_info::default_raid_difficulty_id(),
            Self::LegacyRaid => 0,
        }
    }

    #[cfg(modern_retail_api)]
    fn initial(self) -> i32 {
        match self {
            Self::Dungeon => DUNGEON_NORMAL,
            Self::Raid => 14,
            Self::LegacyRaid => 3,
        }
    }

    /// The client does not test the instance type of a dungeon request.
    #[cfg(classic_client_api)]
    fn accepts(self, _: &SimState, id: i32) -> bool {
        super::difficulty_info::difficulty_row(id)
            .is_some_and(|row| row.is_user_selectable() && (self == Self::Dungeon || row.is_raid()))
    }

    /// The host supplies the raid rows of Forever.
    #[cfg(feature = "client-wowforever")]
    fn accepts(self, sim: &SimState, id: i32) -> bool {
        use super::forever_difficulty_info::is_selectable_raid;
        match self {
            Self::Dungeon => matches!(id, 1 | 2 | 23),
            Self::Raid => is_selectable_raid(sim, id, false),
            Self::LegacyRaid => is_selectable_raid(sim, id, true),
        }
    }

    #[cfg(feature = "retail-12-1-5")]
    fn accepts(self, _: &SimState, id: i32) -> bool {
        match self {
            Self::Dungeon => matches!(id, 1 | 2 | 23),
            Self::Raid => matches!(id, 14..=16),
            Self::LegacyRaid => matches!(id, 3..=6),
        }
    }

    /// The chat line of a changed value. A legacy change prints none on the classic clients.
    fn changed_line(self) -> Option<&'static str> {
        match self {
            Self::Dungeon => Some("ERR_DUNGEON_DIFFICULTY_CHANGED_S"),
            Self::Raid => Some("ERR_RAID_DIFFICULTY_CHANGED_S"),
            Self::LegacyRaid if cfg!(classic_client_api) => None,
            Self::LegacyRaid => Some("ERR_LEGACY_RAID_DIFFICULTY_CHANGED_S"),
        }
    }
}

pub(crate) fn register_all(lua: &mut Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetDungeonDifficultyID", get_dungeon_difficulty)?;
    LuaApiMut::register_function(lua, "GetRaidDifficultyID", get_raid_difficulty)?;
    LuaApiMut::register_function(lua, "GetLegacyRaidDifficultyID", get_legacy_raid_difficulty)?;
    LuaApiMut::register_function(lua, "SetDungeonDifficultyID", set_dungeon_difficulty)?;
    LuaApiMut::register_function(lua, "SetRaidDifficultyID", set_raid_difficulty)?;
    LuaApiMut::register_function(lua, "SetLegacyRaidDifficultyID", set_legacy_raid_difficulty)?;
    #[cfg(classic_client_api)]
    register_classic(lua)?;
    Ok(())
}

#[cfg(classic_client_api)]
fn register_classic(lua: &mut Lua) -> LuaResult<()> {
    super::difficulty_info::register_all(lua)?;
    LuaApiMut::register_function(lua, "GetBaseDifficultyID", get_base_difficulty)?;
    LuaApiMut::register_function(lua, "ResetInstances", reset_instances)
}

#[cfg(classic_client_api)]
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
    let id = i32::from_stack(state, 1)?;
    if !selection.accepts(&*borrow_state(state)?, id) {
        return Ok(0);
    }
    if follows_a_leader(&*borrow_state(state)?) {
        publish_system_line(state, "ERR_NOT_LEADER", None)?;
        return Ok(0);
    }
    // INFERRED: the server refuses a change inside an instance.
    if borrow_state(state)?.world.in_instance {
        return Ok(0);
    }
    let changed = store(&mut *borrow_state_mut(state)?, selection, id);
    if changed {
        announce(state, selection)?;
    }
    // Each reply sends it, also without a change. Mists does not (answer 112).
    #[cfg(modern_retail_api)]
    dispatch_event_now(state, "PLAYER_DIFFICULTY_CHANGED", &[])?;
    Ok(0)
}

/// The chat line with the name of the present value. Without a row for the value there is none.
fn announce(state: &mut LuaState, selection: Selection) -> LuaResult<()> {
    let name = {
        let sim = borrow_state(state)?;
        difficulty_name(&sim, selection.value(&sim))
    };
    match (selection.changed_line(), name) {
        (Some(line), Some(name)) => publish_system_line(state, line, Some(&name)),
        _ => Ok(()),
    }
}

#[cfg(not(feature = "client-wowforever"))]
fn difficulty_name(_: &SimState, id: i32) -> Option<String> {
    super::difficulty_info::difficulty_row(id).map(|row| row.name.clone())
}

#[cfg(feature = "client-wowforever")]
fn difficulty_name(sim: &SimState, id: i32) -> Option<String> {
    let row = sim.forever_difficulty_info.get(&(id as u32))?;
    Some(row.name.clone())
}

/// The lines after the conversion of a group, also without a change: both raid lines for a new raid
/// (answer 540, 2), the dungeon line for a new party (answer 459).
#[cfg(modern_retail_api)]
pub(crate) fn announce_converted_group(state: &mut LuaState, to_raid: bool) -> LuaResult<()> {
    if to_raid {
        announce(state, Selection::Raid)?;
        announce(state, Selection::LegacyRaid)
    } else {
        announce(state, Selection::Dungeon)
    }
}

fn follows_a_leader(sim: &SimState) -> bool {
    sim.party_group_active && !sim.party_members.is_empty() && !is_group_leader(sim, "player")
}

/// Store the selection and tell whether the value changed.
fn store(sim: &mut SimState, selection: Selection, id: i32) -> bool {
    let changed = selection.value(sim) != id;
    *selection.slot(sim) = Some(id);
    changed
}

/// The client sends the request without a check. INFERRED: the server refuses it inside an
/// instance and from a group member who is not the leader.
#[cfg(classic_client_api)]
fn reset_instances(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    if !sim.world.in_instance && !follows_a_leader(&sim) {
        sim.world.instance_reset_requests += 1;
    }
    Ok(0)
}

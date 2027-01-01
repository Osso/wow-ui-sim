//! Why a dungeon of the finder is closed for a group member or for a role.
//! Contract: `docs/specs/lfd-dungeon-locks.md`.

use crate::c_api::helpers::set_table_array;
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::collections::LfgLockState;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

// `Enum.LFGSlotInvalidReason`
const NONE: i32 = 0;
const LEVEL_TOO_LOW: i32 = 2;
const LEVEL_TOO_HIGH: i32 = 3;

struct MemberLock {
    name: String,
    reason: i32,
    sub_reasons: [i32; 2],
    text: Option<String>,
}

/// INFERRED: the level range of the row gives the reason when the host supplied none.
fn level_reason(sim: &SimState, dungeon_id: i32, level: i32) -> i32 {
    let row = sim
        .lfd_dungeons
        .iter()
        .find(|dungeon| dungeon.dungeon_id == dungeon_id);
    match row {
        Some(dungeon) if level < dungeon.min_level => LEVEL_TOO_LOW,
        Some(dungeon) if level > dungeon.max_level => LEVEL_TOO_HIGH,
        _ => NONE,
    }
}

/// Member 1 is the player; the supplied locks are those of the player.
fn member_lock(sim: &SimState, dungeon_id: i32, member: usize) -> Option<MemberLock> {
    let (name, level, supplied) = if member == 1 {
        let supplied = dungeon_locks(sim).find(|lock| lock.lfg_id == dungeon_id);
        (&sim.player.name, sim.player.level, supplied)
    } else {
        let row = sim.party_members.get(member.checked_sub(2)?)?;
        (&row.name, row.level, None)
    };
    Some(MemberLock {
        name: name.clone(),
        reason: supplied.map_or_else(|| level_reason(sim, dungeon_id, level), |lock| lock.reason),
        sub_reasons: supplied.map_or([0; 2], |lock| lock.sub_reasons),
        text: supplied.and_then(|lock| lock.text.clone()),
    })
}

/// The locks of whole dungeons, without the locks of a role.
pub(crate) fn dungeon_locks(sim: &SimState) -> impl Iterator<Item = &LfgLockState> {
    sim.lfg_lock_states
        .iter()
        .filter(|lock| lock.role_id.is_none())
}

/// INFERRED: every group member can have a lock, so the count is the group with the player.
fn get_lfd_lock_player_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.party_members.len() + 1;
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// `name, reason, subReason1, subReason2, secondReasonID, secondReasonString`, in the order that
/// `LFGConstructDeclinedMessage` reads. Reason 0 is no lock.
fn get_lfd_lock_info(state: &mut LuaState) -> LuaResult<u32> {
    let (Val::Num(dungeon), Val::Num(member)) = (stack_val(state, 1), stack_val(state, 2)) else {
        return push_nils(state);
    };
    let lock = member_lock(&*borrow_state(state)?, dungeon as i32, member as usize);
    let Some(lock) = lock else {
        return push_nils(state);
    };
    let name = create_string(state, &lock.name);
    let text = optional_text(state, lock.text.as_deref());
    for value in [
        name,
        Val::Num(f64::from(lock.reason)),
        Val::Num(f64::from(lock.sub_reasons[0])),
        Val::Num(f64::from(lock.sub_reasons[1])),
        Val::Nil,
        text,
    ] {
        state.push(value);
    }
    Ok(6)
}

fn push_nils(state: &mut LuaState) -> LuaResult<u32> {
    for _ in 0..6 {
        state.push(Val::Nil);
    }
    Ok(6)
}

fn optional_text(state: &mut LuaState, text: Option<&str>) -> Val {
    text.map_or(Val::Nil, |text| create_string(state, text))
}

/// The locks of one role in one dungeon, in the field names of `LFGRoleButton_LockReasonsTextTable`.
fn get_lfd_role_lock_info(state: &mut LuaState) -> LuaResult<u32> {
    let locks: Vec<LfgLockState> = match (stack_val(state, 1), stack_val(state, 2)) {
        (Val::Num(dungeon), Val::Num(role)) => borrow_state(state)?
            .lfg_lock_states
            .iter()
            .filter(|lock| lock.lfg_id == dungeon as i32 && lock.role_id == Some(role as i32))
            .cloned()
            .collect(),
        _ => Vec::new(),
    };
    let rows = create_table(state);
    state.push(rows);
    for (index, lock) in locks.iter().enumerate() {
        let row = create_table(state);
        set_table_array(state, rows, index as i64 + 1, row);
        let text = optional_text(state, lock.text.as_deref());
        table_set(state, row, "reason_string", text);
        for (key, number) in [
            ("reason_id", lock.reason),
            ("sub_reason", lock.sub_reasons[0]),
        ] {
            table_set(state, row, key, Val::Num(f64::from(number)));
        }
    }
    Ok(1)
}

/// Wrath: the closed dungeons by ID. INFERRED: the value is the reason; the stock code tests only
/// that it is present.
#[cfg(feature = "client-wrath")]
pub(crate) fn get_lfd_choice_locked_state(state: &mut LuaState) -> LuaResult<u32> {
    let locks: Vec<(i32, i32)> = dungeon_locks(&*borrow_state(state)?)
        .map(|lock| (lock.lfg_id, lock.reason))
        .collect();
    let result = create_table(state);
    state.push(result);
    for (dungeon, reason) in locks {
        set_table_array(
            state,
            result,
            i64::from(dungeon),
            Val::Num(f64::from(reason)),
        );
    }
    Ok(1)
}

pub(super) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetLFDLockPlayerCount", get_lfd_lock_player_count)?;
    LuaApiMut::register_function(lua, "GetLFDLockInfo", get_lfd_lock_info)?;
    LuaApiMut::register_function(lua, "GetLFDRoleLockInfo", get_lfd_role_lock_info)?;
    Ok(())
}

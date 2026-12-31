//! `C_PetBattles.GetNumPets(owner)` + `GetBattleState()`.
//!
//! `owner` follows Blizzard's convention: 1 = player, 2 = enemy; anything
//! else returns 0. `GetBattleState` mirrors `Enum.PetbattleState` — default
//! `0` (no active battle). The sim doesn't simulate pet battles, but tests
//! that exercise PetBattleFrame OnLoad paths can nudge the counts via admin.
//!
//! Admin: `A_Admin.SetPetBattleCounts(player?, enemy?)` plus
//! `A_Admin.SetPetBattleState(state?)` — missing args default to 0.

use crate::c_api::pet_battle_runtime_model::PetBattleMatchmaking;
use crate::lua_api::methods::val_to_string;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::stack_val;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::runtime_error;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub fn get_num_pets(state: &mut LuaState) -> LuaResult<u32> {
    let owner = Option::<f64>::from_stack(state, 1)?.map(|n| n as i32);
    let count = match owner {
        Some(1) => borrow_state(state)?.pet_battles.num_pets_player,
        Some(2) => borrow_state(state)?.pet_battles.num_pets_enemy,
        _ => 0,
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

pub fn get_battle_state(state: &mut LuaState) -> LuaResult<u32> {
    let s = borrow_state(state)?.pet_battles.battle_state;
    state.push(Val::Num(s as f64));
    Ok(1)
}

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    let namespace = crate::c_api::ensure_namespace(state, "C_PetBattles")?;
    table_set_rust_fn_static(state, namespace, "GetNumPets", get_num_pets)?;
    table_set_rust_fn_static(state, namespace, "GetBattleState", get_battle_state)
}

/// `A_Admin.SetPetBattleCounts(player?, enemy?)` — missing args default to 0.
pub fn admin_set_pet_battle_counts(state: &mut LuaState) -> LuaResult<u32> {
    let player = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let enemy = Option::<f64>::from_stack(state, 2)?.unwrap_or(0.0) as i32;
    let player = player.max(0);
    let enemy = enemy.max(0);
    {
        let mut st = borrow_state_mut(state)?;
        st.pet_battles.num_pets_player = player;
        st.pet_battles.num_pets_enemy = enemy;
    }
    Ok(0)
}

/// `A_Admin.SetPetBattleState(state?)` — missing arg clears to 0.
pub fn admin_set_pet_battle_state(state: &mut LuaState) -> LuaResult<u32> {
    let s = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    {
        let mut st = borrow_state_mut(state)?;
        st.pet_battles.battle_state = s;
    }
    Ok(0)
}

pub fn admin_set_pet_battle_availability(state: &mut LuaState) -> LuaResult<u32> {
    let trap_state = u8::try_from(i32::from_stack(state, 1)?)
        .map_err(|_| runtime_error("pet battle trap state must fit in u8"))?;
    let action_available = read_boolean(state, 2)?;
    let trap_error = i32::from_stack(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    let runtime = &mut sim.pet_battles.runtime;
    runtime.player_trap_state = trap_state;
    runtime.action_available = action_available;
    runtime.trap_error = trap_error;
    Ok(0)
}

pub fn admin_set_pet_battle_team_state(state: &mut LuaState) -> LuaResult<u32> {
    let local_team_present = read_boolean(state, 1)?;
    let skip_blocking = read_boolean(state, 2)?;
    let should_select = read_boolean(state, 3)?;
    let opponent_is_npc = read_boolean(state, 4)?;
    let mut sim = borrow_state_mut(state)?;
    let runtime = &mut sim.pet_battles.runtime;
    runtime.local_team_present = local_team_present;
    runtime.local_team_skip_blocking = skip_blocking;
    runtime.local_team_should_select = should_select;
    runtime.opponent_is_npc = opponent_is_npc;
    Ok(0)
}

pub fn admin_set_pet_battle_matchmaking_info(state: &mut LuaState) -> LuaResult<u32> {
    let status = read_matchmaking_status(state)?;
    let estimated_time = read_nonnegative_integer(state, 2, "estimatedTime")?;
    let queued_time_ms = read_nonnegative_integer(state, 3, "queuedTimeMilliseconds")?;
    let can_accept = read_boolean(state, 4)?;
    borrow_state_mut(state)?.pet_battles.runtime.matchmaking = PetBattleMatchmaking {
        status,
        estimated_time,
        queued_time_ms,
        can_accept,
    };
    Ok(0)
}

fn read_matchmaking_status(state: &mut LuaState) -> LuaResult<u8> {
    let value = stack_val(state, 1);
    let status = match value {
        Val::Nil => return Ok(0),
        Val::Str(_) => val_to_string(state, value),
        _ => None,
    };
    match status.as_deref() {
        Some("queued") => Ok(1),
        Some("suspended") => Ok(2),
        Some("proposal") => Ok(3),
        Some("entry") => Ok(4),
        _ => Err(runtime_error(
            "pet battle matchmaking status must be nil, queued, suspended, proposal, or entry",
        )),
    }
}

fn read_nonnegative_integer(state: &LuaState, index: i32, field: &str) -> LuaResult<i32> {
    match stack_val(state, index) {
        Val::Num(value)
            if value.is_finite()
                && value.fract() == 0.0
                && (0.0..=f64::from(i32::MAX)).contains(&value) =>
        {
            Ok(value as i32)
        }
        _ => Err(runtime_error(format!(
            "pet battle matchmaking {field} must be a nonnegative integer"
        ))),
    }
}

pub fn admin_set_pet_battle_effect_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = val_to_string(state, stack_val(state, 1))
        .ok_or_else(|| runtime_error("pet battle effect name must be a string"))?;
    borrow_state_mut(state)?
        .pet_battles
        .runtime
        .effect_names
        .push(name);
    Ok(0)
}

fn read_boolean(state: &LuaState, index: i32) -> LuaResult<bool> {
    match stack_val(state, index) {
        Val::Bool(value) => Ok(value),
        _ => Err(runtime_error("pet battle input must be a boolean")),
    }
}

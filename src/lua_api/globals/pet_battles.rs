//! `C_PetBattles.GetNumPets(owner)` + `GetBattleState()`.
//!
//! `owner` follows Blizzard's convention: 1 = player, 2 = enemy; anything
//! else returns 0. `GetBattleState` mirrors `Enum.PetbattleState` — default
//! `0` (no active battle). The sim doesn't simulate pet battles, but tests
//! that exercise PetBattleFrame OnLoad paths can nudge the counts via admin.
//!
//! Admin: `A_Admin.SetPetBattleCounts(player?, enemy?)` plus
//! `A_Admin.SetPetBattleState(state?)` — missing args default to 0.

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
use crate::c_api::pet_battle_runtime_model::PetBattleMatchmaking;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
use crate::lua_api::methods::val_to_string;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table};
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
use crate::lua_api::methods::{table_get, table_set};
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
use crate::lua_bridge::stack_val;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
use rilua::runtime_error;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const PET_BATTLE_RUNTIME_STATE_KEY: &str = "__wow_pet_battle_state";
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const NUM_PETS_PLAYER_KEY: &str = "numPetsPlayer";
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const NUM_PETS_ENEMY_KEY: &str = "numPetsEnemy";
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const BATTLE_STATE_KEY: &str = "battleState";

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
    let sim_state = borrow_state(state)?.pet_battles.battle_state;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    let s = sim_state;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    let s = {
        let runtime_state = runtime_state_i32(state, BATTLE_STATE_KEY).unwrap_or(0);
        if runtime_state != 0 {
            runtime_state
        } else {
            sim_state
        }
    };
    state.push(Val::Num(s as f64));
    Ok(1)
}

fn ensure_c_pet_battles_table(state: &mut LuaState) -> GcRef<Table> {
    let key = state.gc.intern_string_static(b"C_PetBattles");
    let global = state.global;
    let existing = state
        .gc
        .tables
        .get(global)
        .map(|t| t.get_str(key, &state.gc.string_arena));
    if let Some(Val::Table(r)) = existing {
        return r;
    }
    let new_val = create_table(state);
    let Val::Table(new_ref) = new_val else {
        unreachable!("create_table must return a table");
    };
    if let Some(global_table) = state.gc.tables.get_mut(global) {
        let _ = global_table.raw_set(Val::Str(key), new_val, &state.gc.string_arena);
    }
    state.gc.barrier_back(global);
    new_ref
}

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    use rilua::LuaApiMut;
    let state = lua.state_mut();
    let table_ref = ensure_c_pet_battles_table(state);
    table_set_rust_fn_static(state, table_ref, "GetNumPets", get_num_pets)?;
    table_set_rust_fn_static(state, table_ref, "GetBattleState", get_battle_state)?;
    Ok(())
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
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    sync_legacy_counts(state, player, enemy);
    Ok(0)
}

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
fn sync_legacy_counts(state: &mut LuaState, player: i32, enemy: i32) {
    let runtime_state = get_or_create_runtime_state(state);
    table_set(
        state,
        runtime_state,
        NUM_PETS_PLAYER_KEY,
        Val::Num(player as f64),
    );
    table_set(
        state,
        runtime_state,
        NUM_PETS_ENEMY_KEY,
        Val::Num(enemy as f64),
    );
}

/// `A_Admin.SetPetBattleState(state?)` — missing arg clears to 0.
pub fn admin_set_pet_battle_state(state: &mut LuaState) -> LuaResult<u32> {
    let s = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    {
        let mut st = borrow_state_mut(state)?;
        st.pet_battles.battle_state = s;
    }
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    {
        let runtime_state = get_or_create_runtime_state(state);
        table_set(state, runtime_state, BATTLE_STATE_KEY, Val::Num(s as f64));
    }
    Ok(0)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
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

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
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

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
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

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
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

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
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

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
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

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn read_boolean(state: &LuaState, index: i32) -> LuaResult<bool> {
    match stack_val(state, index) {
        Val::Bool(value) => Ok(value),
        _ => Err(runtime_error("pet battle input must be a boolean")),
    }
}

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
fn runtime_state_i32(state: &mut LuaState, key: &str) -> Option<i32> {
    match runtime_state(state).map(|runtime_state| table_get(state, runtime_state, key)) {
        Some(Val::Num(value)) => Some(value as i32),
        _ => None,
    }
}

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
fn runtime_state(state: &mut LuaState) -> Option<Val> {
    let runtime_state = table_get(
        state,
        Val::Table(state.global),
        PET_BATTLE_RUNTIME_STATE_KEY,
    );
    (!matches!(runtime_state, Val::Nil)).then_some(runtime_state)
}

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) fn get_or_create_runtime_state(state: &mut LuaState) -> Val {
    runtime_state(state).unwrap_or_else(|| {
        let runtime_state = create_table(state);
        table_set(
            state,
            Val::Table(state.global),
            PET_BATTLE_RUNTIME_STATE_KEY,
            runtime_state,
        );
        runtime_state
    })
}

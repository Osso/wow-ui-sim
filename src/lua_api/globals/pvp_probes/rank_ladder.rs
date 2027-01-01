//! The PvP rank ladder of the Classic clients.

use super::stack_i32;
use crate::lua_api::globals::strings::client_string;
use crate::lua_api::methods::{borrow_state, create_string, val_to_string};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(super) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetPVPRankInfo", get_pvp_rank_info)?;
    LuaApiMut::register_function(lua, "UnitPVPRank", unit_pvp_rank)?;
    LuaApiMut::register_function(lua, "GetPVPRankProgress", get_pvp_rank_progress)?;
    Ok(())
}

/// `GetPVPRankInfo(rank, faction)`: the client texts `PVP_RANK_<rank>_<faction>`, where rank 5 is the
/// first of the ladder. INFERRED from the texts and the 14 rank badges. UNKNOWN for rank 0.
fn get_pvp_rank_info(state: &mut LuaState) -> LuaResult<u32> {
    let rank = stack_i32(state, 1).unwrap_or(0);
    let faction = match stack_i32(state, 2) {
        Some(faction) => faction,
        None => i32::from(!borrow_state(state)?.player.is_horde()),
    };
    let rank_name = match rank {
        1..=19 if matches!(faction, 0 | 1) => {
            client_string(state, &format!("PVP_RANK_{rank}_{faction}"))?
        }
        _ => create_string(state, "None"),
    };
    state.push(rank_name);
    state.push(Val::Num((rank - 4).max(0).into()));
    Ok(2)
}

/// Wrath has no ladder any more, so every rank is 0 (INFERRED).
fn unit_pvp_rank(state: &mut LuaState) -> LuaResult<u32> {
    let rank = if cfg!(not(feature = "client-wrath")) && stack_arg_is_player(state, 1) {
        borrow_state(state)?.player.honor_level
    } else {
        0
    };
    state.push(Val::Num(rank as f64));
    Ok(1)
}

fn get_pvp_rank_progress(state: &mut LuaState) -> LuaResult<u32> {
    let progress = borrow_state(state)?.pvp_honor.rank_progress;
    state.push(Val::Num(progress));
    Ok(1)
}

fn stack_arg_is_player(state: &LuaState, index: i32) -> bool {
    val_to_string(state, stack_val(state, index)).as_deref() == Some("player")
}

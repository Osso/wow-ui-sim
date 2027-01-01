use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(crate) use sim_base::lua_api::globals::unit_probes::is_player_or_their_pet;
pub(crate) use sim_base::lua_api::globals::unit_probes::resolve_unit_is_player;

pub fn unit_is_player(state: &mut LuaState) -> LuaResult<u32> {
    push_unit_is_player(state)
}

pub fn unit_is_human_player(state: &mut LuaState) -> LuaResult<u32> {
    push_unit_is_player(state)
}

fn push_unit_is_player(state: &mut LuaState) -> LuaResult<u32> {
    let unit = match crate::lua_bridge::stack_val(state, 1) {
        Val::Str(s) => {
            let arena = &state.gc.string_arena;
            arena
                .get(s)
                .and_then(|lua_str| std::str::from_utf8(lua_str.data()).ok())
                .map(str::to_owned)
        }
        _ => None,
    };
    let is_player = match unit {
        Some(token) => {
            let sim = borrow_state(state)?;
            resolve_unit_is_player(&sim, &token)
        }
        None => false,
    };
    state.push(Val::Bool(is_player));
    Ok(1)
}

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    use rilua::LuaApiMut;
    let state = lua.state_mut();
    table_set_rust_fn_static(state, state.global, "UnitIsPlayer", unit_is_player)?;
    table_set_rust_fn_static(
        state,
        state.global,
        "UnitIsHumanPlayer",
        unit_is_human_player,
    )?;
    Ok(())
}

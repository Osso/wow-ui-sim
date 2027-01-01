//! Host-supplied totem slots share one snapshot across info and duration queries.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::texture_result::push_texture;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
pub use sim_base::lua_api::globals::real::totems::Totem;
pub(crate) use sim_base::lua_api::globals::real::totems::active_totem;
pub(crate) use sim_base::lua_api::globals::real::totems::remaining_milliseconds;

pub mod lifecycle;
pub mod multi_cast;
#[cfg(modern_retail_api)]
pub(crate) use lifecycle::active_totem_argument;

pub fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetTotemInfo", get_totem_info)?;
    if cfg!(feature = "retail-12-0-5") || ACTIVE == ClientProfile::WowForever {
        LuaApiMut::register_function(lua, "GetNumTotemSlots", get_num_totem_slots)?;
    }
    #[cfg(feature = "totem-duration")]
    LuaApiMut::register_function(lua, "GetTotemDuration", get_totem_duration)?;
    multi_cast::register(lua)?;
    lifecycle::register(lua)
}

fn read_totem(state: &LuaState) -> LuaResult<Option<Totem>> {
    let slot = u32::from_stack(state, 1)? as usize;
    active_totem(state, slot)
}

fn get_totem_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(totem) = read_totem(state)? else {
        state.push(Val::Bool(false));
        state.push(Val::Nil);
        state.push(Val::Num(0.0));
        state.push(Val::Num(0.0));
        state.push(Val::Nil);
        return Ok(5);
    };

    state.push(Val::Bool(true));
    let name = create_string(state, &totem.name);
    state.push(name);
    state.push(Val::Num(totem.start_time));
    state.push(Val::Num(totem.duration));
    push_texture(state, totem.icon);
    if ACTIVE == ClientProfile::WowForever {
        state.push(Val::Num(totem.mod_rate));
        state.push(Val::Num(f64::from(totem.spell_id)));
        return Ok(7);
    }
    Ok(5)
}

fn get_num_totem_slots(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.totem_slots.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

#[cfg(feature = "totem-duration")]
fn get_totem_duration(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: inactive/out-of-range slots have an empty duration object.
    let (start, duration, rate) = read_totem(state)?.map_or((0.0, 0.0, 1.0), |totem| {
        // VERIFIED R88h227: the Forever configuration forwards the raw times and rate.
        let rate = if ACTIVE == ClientProfile::WowForever {
            totem.mod_rate
        } else {
            1.0
        };
        (totem.start_time, totem.duration, rate)
    });
    crate::lua_api::globals::lua_duration_object::push_timed_duration_object_with_rate(
        state, start, duration, rate,
    )
}

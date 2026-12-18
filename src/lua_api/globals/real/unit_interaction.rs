//! Read-only interaction capabilities on existing resolved unit snapshots.
use crate::lua_api::game_data::UnitInteraction;
use crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::FromStack;
use rilua::{LuaApiMut, LuaResult, Val, vm::state::LuaState};

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    let state = lua.state_mut();
    LuaApiMut::register_function(state, "UnitIsGameObject", is_game_object)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        LuaApiMut::register_function(state, "UnitHasLootInteraction", has_loot)?;
        LuaApiMut::register_function(state, "UnitIsInInteractRange", in_range)?;
        LuaApiMut::register_function(state, "UnitIsInteractable", interactable)?;
        LuaApiMut::register_function(state, "SetUnitCursorTexture", set_unit_cursor_texture)?;
    }
    Ok(())
}

fn query(state: &mut LuaState, predicate: fn(UnitInteraction) -> bool) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let result = resolve_unit_snapshot(&*borrow_state(state)?, &unit)
        .is_some_and(|unit| predicate(unit.interaction));
    state.push(Val::Bool(result));
    Ok(1)
}

fn is_game_object(state: &mut LuaState) -> LuaResult<u32> {
    query(state, |value| value.is_game_object)
}
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn has_loot(state: &mut LuaState) -> LuaResult<u32> {
    query(state, |value| value.has_loot)
}
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn in_range(state: &mut LuaState) -> LuaResult<u32> {
    query(state, |value| value.in_range)
}
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn interactable(state: &mut LuaState) -> LuaResult<u32> {
    query(state, |value| value.interactable)
}

// Retail UnitDocumentation.lua:586; Forever :595.
// INFERRED: the default selection uses supplied art for the resolved unit (R88h232).
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_unit_cursor_texture(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::{call_function_state, create_string, frame_id_from_stack};
    use crate::lua_bridge::stack_val;
    frame_id_from_stack(state, 1)?;
    let texture = stack_val(state, 1);
    let unit = String::from_stack(state, 2)?;
    let art = {
        let sim = borrow_state(state)?;
        resolve_unit_snapshot(&sim, &unit)
            .and_then(|unit| sim.unit_cursor_art.get(&unit.guid).cloned())
    };
    let Some(art) = art else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let method = create_string(state, "SetTexture");
    let setter = state.gettable(texture, method)?;
    let art = create_string(state, &art);
    let result = call_function_state(state, setter, &[texture, art])?;
    state.push(Val::Bool(matches!(result, Val::Bool(true))));
    Ok(1)
}

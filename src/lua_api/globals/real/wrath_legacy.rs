//! Wrath-only modeled legacy adapters; source-grounded positions, explicit inputs.
mod action_bar;
mod companions;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

fn set_map_zoom(state: &mut LuaState) -> LuaResult<u32> {
    let continent = i32::from_stack(state, 1)?;
    let zone = Option::<i32>::from_stack(state, 2)?.unwrap_or(0);
    borrow_state_mut(state)?.wrath_legacy.selected_map = (continent, zone);
    Ok(0)
}
fn get_current_map_continent(state: &mut LuaState) -> LuaResult<u32> {
    let continent = borrow_state(state)?.wrath_legacy.selected_map.0;
    state.push(Val::Num(continent as f64));
    Ok(1)
}
fn get_current_map_zone(state: &mut LuaState) -> LuaResult<u32> {
    let zone = borrow_state(state)?.wrath_legacy.selected_map.1;
    state.push(Val::Num(zone as f64));
    Ok(1)
}
fn get_num_map_landmarks(state: &mut LuaState) -> LuaResult<u32> {
    let count = {
        let sim = borrow_state(state)?;
        sim.wrath_legacy
            .landmarks
            .get(&sim.wrath_legacy.selected_map)
            .map_or(0, Vec::len)
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}
fn get_map_landmark_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let row = {
        let sim = borrow_state(state)?;
        sim.wrath_legacy
            .landmarks
            .get(&sim.wrath_legacy.selected_map)
            .and_then(|rows| usize::try_from(index - 1).ok().and_then(|i| rows.get(i)))
            .cloned()
    };
    let Some(row) = row else {
        return Ok(0);
    };
    let name = create_string(state, &row.name);
    let description = create_string(state, &row.description);
    state.push(name);
    state.push(description);
    for value in [
        row.texture_index as f64,
        row.x,
        row.y,
        row.map_link_id as f64,
    ] {
        state.push(Val::Num(value));
    }
    Ok(6)
}
fn request_battleground_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    #[cfg(feature = "client-wrath")]
    {
        sim.wrath_legacy.requested_battleground_type = usize::try_from(index).unwrap_or(0);
    }
    sim.wrath_legacy.requested_battlefield = usize::try_from(index)
        .ok()
        .filter(|i| *i > 0 && *i <= sim.wrath_legacy.battlefields.len());
    Ok(0)
}
fn get_battlefield_info(state: &mut LuaState) -> LuaResult<u32> {
    let row = {
        let sim = borrow_state(state)?;
        sim.wrath_legacy
            .requested_battlefield
            .and_then(|i| sim.wrath_legacy.battlefields.get(i - 1))
            .cloned()
    };
    let Some(row) = row else {
        return Ok(0);
    };
    let name = create_string(state, &row.name);
    let description = create_string(state, &row.description);
    state.push(name);
    state.push(description);
    state.push(Val::Num(row.max_group as f64));
    Ok(3)
}
fn set_who_to_ui(state: &mut LuaState) -> LuaResult<u32> {
    let flag = i32::from_stack(state, 1)?;
    let enabled = match flag {
        0 => false,
        1 => true,
        _ => return Err(runtime_error("SetWhoToUI expects 0 or 1")),
    };
    borrow_state_mut(state)?.who_routing.to_ui = enabled;
    Ok(0)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    action_bar::register(lua)?;
    // Minimap_SetPing needs the native global alias, not a missing-function placeholder.
    // 12340 FrameScript compat text publishes random, not randomseed.
    lua.exec("sqrt = math.sqrt; random = math.random")?;
    super::legacy_skills::register_all(lua)?;
    LuaApiMut::register_function(lua, "SetMapZoom", set_map_zoom)?;
    LuaApiMut::register_function(lua, "GetCurrentMapContinent", get_current_map_continent)?;
    LuaApiMut::register_function(lua, "GetCurrentMapZone", get_current_map_zone)?;
    LuaApiMut::register_function(lua, "GetNumMapLandmarks", get_num_map_landmarks)?;
    LuaApiMut::register_function(lua, "GetMapLandmarkInfo", get_map_landmark_info)?;
    LuaApiMut::register_function(
        lua,
        "RequestBattlegroundInstanceInfo",
        request_battleground_info,
    )?;
    LuaApiMut::register_function(lua, "GetBattlefieldInfo", get_battlefield_info)?;
    companions::register(lua)?;
    LuaApiMut::register_function(lua, "SetWhoToUI", set_who_to_ui)?;
    LuaApiMut::register_function(lua, "SendWho", crate::c_api::who_routing::send_who)?;
    Ok(())
}

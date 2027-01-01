//! Wrath-only modeled legacy adapters; source-grounded positions, explicit inputs.
mod action_bar;
pub(super) mod companions;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::BattlemasterOffer;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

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
/// The answer of the server is the battleground that the battlemaster window shows.
fn request_battleground_info(state: &mut LuaState) -> LuaResult<u32> {
    let row = usize::try_from(i32::from_stack(state, 1)?)
        .ok()
        .and_then(|index| index.checked_sub(1));
    let mut sim = borrow_state_mut(state)?;
    let offer = &mut sim.battlemaster_offer;
    if offer.battleground_row != row {
        offer.battleground_row = row;
        offer.instance_ids.clear();
        offer.selected_line = 0;
    }
    Ok(0)
}

pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function("OpenBattlemaster", open_battlemaster)
}

/// `A_Admin.OpenBattlemaster(name, canJoinAsGroup, instanceID, ...)`: the player talks to the
/// battlemaster of this battleground.
fn open_battlemaster(state: &mut LuaState) -> LuaResult<u32> {
    let (name, can_join_as_group) = <(String, bool)>::from_stack(state, 1)?;
    let arguments = (state.top - state.base) as i32;
    let instance_ids = (3..=arguments)
        .map(|index| i32::from_stack(state, index))
        .collect::<LuaResult<_>>()?;
    {
        let mut sim = borrow_state_mut(state)?;
        let mut rows = sim.pvp_catalog.battlegrounds.iter();
        let row = rows
            .position(|row| row.name == name)
            .ok_or_else(|| runtime_error(format!("unknown battleground: {name}")))?;
        sim.battlemaster_offer = BattlemasterOffer {
            battleground_row: Some(row),
            instance_ids,
            can_join_as_group,
            selected_line: 0,
            is_open: true,
        };
    }
    dispatch_event_now(state, "BATTLEFIELDS_SHOW", &[])?;
    Ok(0)
}

/// The stock windows call this from `OnHide`, also when no battlemaster is open
/// (`PVPBattlegroundFrame.lua:251`).
fn close_battlefield(state: &mut LuaState) -> LuaResult<u32> {
    let was_open = std::mem::take(&mut borrow_state_mut(state)?.battlemaster_offer.is_open);
    if was_open {
        dispatch_event_now(state, "BATTLEFIELDS_CLOSED", &[])?;
    }
    Ok(0)
}

/// name, description, maxGroup, canEnter, isHoliday, isRandom (BattlefieldFrame.lua:463).
/// A battleground that the host supplies has the first three only.
fn get_battlefield_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(row) = borrow_state(state)?.battlemaster_offer.battleground_row else {
        return Ok(0);
    };
    let supplied = borrow_state(state)?
        .wrath_legacy
        .battlefields
        .get(row)
        .cloned();
    if let Some(battlefield) = supplied {
        let name = create_string(state, &battlefield.name);
        let description = create_string(state, &battlefield.description);
        state.push(name);
        state.push(description);
        state.push(Val::Num(battlefield.max_group as f64));
        return Ok(3);
    }
    let record = {
        let sim = borrow_state(state)?;
        sim.pvp_catalog.battleground(row, sim.player.level)
    };
    let Some(record) = record else {
        return Ok(0);
    };
    let name = create_string(state, &record.name);
    // INFERRED: the text of the battleground record; the map texts are not modeled.
    let description = create_string(state, &record.long_description);
    for value in [
        name,
        description,
        // The largest group is not modeled; the window then shows "Join as Group".
        Val::Nil,
        Val::Bool(record.can_enter),
        Val::Bool(record.is_holiday),
        Val::Bool(record.is_random),
    ] {
        state.push(value);
    }
    Ok(6)
}

/// hasWin, winHonor, winArena, lossHonor, lossArena (BattlefieldFrame.lua:509). The model has
/// no reward amounts; the window hides an amount of zero.
fn push_battleground_bonus(state: &mut LuaState, has_win: bool) -> LuaResult<u32> {
    state.push(Val::Bool(has_win));
    for _ in 0..4 {
        state.push(Val::Num(0.0));
    }
    Ok(5)
}

fn get_random_battleground_bonus(state: &mut LuaState) -> LuaResult<u32> {
    let has_win = borrow_state(state)?
        .world
        .random_bg_info
        .as_ref()
        .is_some_and(|info| info.has_random_win_today);
    push_battleground_bonus(state, has_win)
}

fn get_holiday_battleground_bonus(state: &mut LuaState) -> LuaResult<u32> {
    push_battleground_bonus(state, false)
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
    LuaApiMut::register_function(lua, "CloseBattlefield", close_battlefield)?;
    LuaApiMut::register_function(
        lua,
        "GetRandomBGHonorCurrencyBonuses",
        get_random_battleground_bonus,
    )?;
    LuaApiMut::register_function(
        lua,
        "GetHolidayBGHonorCurrencyBonuses",
        get_holiday_battleground_bonus,
    )?;
    companions::register(lua)?;
    LuaApiMut::register_function(lua, "SetWhoToUI", set_who_to_ui)?;
    LuaApiMut::register_function(lua, "SendWho", crate::c_api::who_routing::send_who)?;
    Ok(())
}

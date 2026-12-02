//! Server-supplied guild reward catalog (R88h155).

use crate::c_api::c_guild_info::GuildRequest;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GuildReward {
    #[serde(rename = "itemID")]
    pub item_id: u32,
    #[serde(rename = "achievementID", default)]
    pub achievement_id: u32,
    pub reputation_rank: u8,
    pub price: u32,
}

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "RequestGuildRewards", request_rewards)?;
    LuaApiMut::register_function(lua, "GetNumGuildRewards", count_rewards)?;
    LuaApiMut::register_function(lua, "GetGuildRewardInfo", read_reward)
}

fn request_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    if sim.player.present && sim.guild_request_inputs.transport_available {
        sim.guild_request_inputs
            .submitted
            .push(GuildRequest::RefreshRewards);
    }
    Ok(0)
}

fn count_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.guild_rewards.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn read_reward(state: &mut LuaState) -> LuaResult<u32> {
    let ordinal = i64::from_stack(state, 1)?;
    let reward = {
        let sim = borrow_state(state)?;
        lookup_reward(&sim, ordinal)
    };
    let Some((row, item_name, item_icon)) = reward else {
        return Ok(0);
    };
    let name = if item_name.is_empty() {
        Val::Nil
    } else {
        create_string(state, item_name)
    };
    let icon = if item_icon == 0 {
        Val::Nil
    } else {
        Val::Num(f64::from(item_icon))
    };
    let reputation = f64::from(row.reputation_rank) + 1.0;
    state.push(Val::Num(f64::from(row.achievement_id)));
    state.push(Val::Num(f64::from(row.item_id)));
    state.push(name);
    state.push(icon);
    state.push(Val::Num(reputation));
    state.push(Val::Num(f64::from(row.price)));
    Ok(6)
}

fn lookup_reward(sim: &SimState, ordinal: i64) -> Option<(GuildReward, &'static str, u32)> {
    if !sim.player.present {
        return None;
    }
    let index = usize::try_from(ordinal.checked_sub(1)?).ok()?;
    let row = *sim.guild_rewards.get(index)?;
    let item = sim.item_info(row.item_id)?;
    Some((row, item.name, item.icon_file_data_id))
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetGuildRewards", supply_rewards)?
        .set_function("SetGuildRequestTransportAvailable", supply_connection)
}

fn supply_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let rows = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid guild rewards: {error}")))?;
    borrow_state_mut(state)?.guild_rewards = rows;
    Ok(0)
}

fn supply_connection(state: &mut LuaState) -> LuaResult<u32> {
    let available = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .guild_request_inputs
        .transport_available = available;
    Ok(0)
}

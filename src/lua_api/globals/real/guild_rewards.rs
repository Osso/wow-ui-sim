//! Server-supplied guild reward catalog (R88h155).

use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, runtime_error};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GuildReward {
    #[serde(rename = "itemID")]
    pub item_id: u32,
    #[serde(rename = "achievementID", default)]
    pub achievement_id: u32,
    pub reputation_rank: u8,
    pub price: u32,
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

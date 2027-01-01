//! INFERRED legacy Battle.net friend counts from supplied friend and game-account state.

use sim_social::lua_api::globals::real::battle_net_friends::register_friend_list;
#[cfg(any(modern_retail_api, classic_client_api))]
pub(crate) mod battle_tag_checks;
#[cfg(classic_client_api)]
mod classic;
mod friend_of_friend;
#[cfg(any(modern_retail_api, classic_client_api))]
mod group_requests;
mod requests;
#[cfg(feature = "client-wrath")]
mod wrath;
#[cfg(feature = "client-wrath")]
mod wrath_account;
#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_conversations;
#[cfg(modern_retail_api)]
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    #[cfg(classic_client_api)]
    register_classic(lua)?;
    #[cfg(feature = "client-wrath")]
    register_wrath(lua)?;
    let state = lua.state_mut();
    register_friend_requests(state)?;
    #[cfg(any(modern_retail_api, classic_client_api))]
    {
        group_requests::register(state)?;
        battle_tag_checks::register(state)?;
    }
    register_friend_list(state)
}

/// The friends-of-friends reads and the invite that Retail sends by name.
fn register_friend_requests(state: &mut LuaState) -> LuaResult<()> {
    friend_of_friend::register(state)?;
    #[cfg(modern_retail_api)]
    table_set_rust_fn_static(
        state,
        state.global,
        "BNSendFriendInvite",
        crate::c_api::c_battle_net::send_friend_request,
    )?;
    requests::register_by_id(state)?;
    Ok(())
}

#[cfg(classic_client_api)]
fn register_classic(lua: &mut rilua::Lua) -> LuaResult<()> {
    super::bnet_friend_actions::register(lua)?;
    super::bnet_friend_index::register_all(lua)?;
    classic::register(lua.state_mut())?;
    requests::register(lua.state_mut())
}

#[cfg(feature = "client-wrath")]
fn register_wrath(lua: &mut rilua::Lua) -> LuaResult<()> {
    super::bnet_friend_actions::register(lua)?;
    wrath::register(lua.state_mut())?;
    wrath_account::register(lua.state_mut())?;
    requests::register(lua.state_mut())?;
    wrath_conversations::register(lua.state_mut())
}

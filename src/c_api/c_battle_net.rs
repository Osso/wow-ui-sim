use crate::c_api::helpers::ensure_namespace;
#[cfg(community_api)]
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub use sim_base::c_api::c_battle_net::Presence;
use sim_social::c_api::c_battle_net::register_friend_query_methods;
#[cfg(feature = "bnet-presence")]
use sim_social::c_api::c_battle_net::register_presence_methods;
#[cfg(modern_retail_api)]
use sim_social::c_api::c_battle_net::register_profile_battle_net_methods;
use sim_social::c_api::c_battle_net::register_texture_methods;
#[cfg(modern_retail_api)]
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath",
    classic_client_api
))]
pub(crate) use sim_social::c_api::c_battle_net::send_friend_request;

#[cfg(any(modern_retail_api, classic_client_api, feature = "client-wrath"))]
pub(crate) mod blocked;
#[cfg(any(feature = "bnet-chat", feature = "client-wrath"))]
pub(crate) mod outgoing;

pub(crate) fn register_c_battle_net_surface(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_BattleNet")?;
    register_texture_methods(state, table_ref)?;
    #[cfg(feature = "bnet-presence")]
    register_presence_methods(state, table_ref)?;
    #[cfg(feature = "bnet-chat")]
    outgoing::register(state, table_ref)?;
    register_friend_query_methods(state, table_ref)?;
    // BattleNetDocumentation.lua of each client with this namespace declares it.
    #[cfg(community_api)]
    table_set_rust_fn_static(
        state,
        table_ref,
        "SendGameData",
        super::addon_messages::send_game_data,
    )?;
    #[cfg(modern_retail_api)]
    register_profile_battle_net_methods(state, table_ref)?;
    Ok(())
}

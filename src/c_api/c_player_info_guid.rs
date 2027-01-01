pub(crate) use sim_system::c_api::c_player_info_guid::register;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_system::c_api::c_player_info_guid::register_admin;
use sim_system::c_api::c_player_info_guid::update_registration;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod supplemental;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::WowLuaEnv;
use rilua::LuaApiMut;

/// Apply Forever's Game API installer surface to the selected screen.
pub(crate) fn update_screen_registration(env: &WowLuaEnv, is_glue: bool) {
    if ACTIVE != ClientProfile::WowForever {
        return;
    }

    let mut lua = env.lua.borrow_mut();
    update_registration(lua.state_mut(), !is_glue)
        .expect("register C_PlayerInfo.GUIDIsPlayer for the selected screen");
}

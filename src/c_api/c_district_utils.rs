use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::WowLuaEnv;
use rilua::LuaApiMut;
pub use sim_base::c_api::c_district_utils::SuperDistrictInfo;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_system::c_api::c_district_utils::register_admin;
pub(crate) use sim_system::c_api::c_district_utils::register_ptr_game_surface;
use sim_system::c_api::c_district_utils::update_registration;

/// Update the profile's `GetSuperDistrictInfo` registration for the selected screen.
pub(crate) fn update_screen_registration(env: &WowLuaEnv, is_glue: bool) {
    if !matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        return;
    }

    let should_register = match ACTIVE {
        ClientProfile::Ptr => true,
        ClientProfile::WowForever => is_glue,
        _ => false,
    };
    let mut lua = env.lua.borrow_mut();
    update_registration(lua.state_mut(), should_register)
        .expect("register C_DistrictUtils.GetSuperDistrictInfo on the selected screen");
}

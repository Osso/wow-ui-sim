#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
use crate::lua_api::WowLuaEnv;
pub(crate) use sim_social::c_api::c_wow_token_ui::register;

/// Apply a token-status update supplied by the simulated server.
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
pub fn set_feature_status(env: &WowLuaEnv, enabled: bool) -> crate::Result<()> {
    env.state()
        .borrow_mut()
        .wow_token
        .auction_house_feature_enabled = enabled;
    env.fire_event("TOKEN_STATUS_CHANGED")
}

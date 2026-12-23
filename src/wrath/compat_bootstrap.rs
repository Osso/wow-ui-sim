//! Loader for the wrath compatibility Lua bootstrap.
//!
//! The bundled `compat_bootstrap.lua` supplies wrath-only globals (Lua-5.0
//! string/math aliases, frame-reference proxies, ~80 stub API functions)
//! that wrath FrameXML and addons rely on but standard Lua 5.1 / retail
//! WoW don't expose.

const WRATH_COMPAT_BOOTSTRAP_LUA: &str = include_str!("compat_bootstrap.lua");
#[cfg(feature = "client-wrath")]
const WRATH_COMPAT_FRAME_PROXIES_LUA: &str = include_str!("compat_frame_proxies.lua");

/// Loads the wrath/mists-shared compat bootstrap (function stubs and Lua-5.0 aliases).
///
/// Safe to invoke under both `client-wrath` and `client-mists` — every entry
/// is `if rawget(_G, "X") == nil then ... end` so existing definitions from a
/// real `Blizzard_SharedXML` addon take precedence.
pub fn init(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(feature = "client-wrath")]
    crate::lua_api::globals::real::wrath_legacy::register_all(lua)?;
    #[cfg(feature = "client-wrath")]
    crate::lua_api::globals::real::wrath_legacy_lfg::register_all(lua)?;
    #[cfg(feature = "client-wrath")]
    crate::lua_api::globals::real::wrath_talent_groups::register(lua)?;
    #[cfg(feature = "client-wrath")]
    crate::lua_api::globals::real::wrath_minimap_arrows::register(lua)?;
    #[cfg(feature = "client-wrath")]
    crate::lua_api::globals::real::wrath_calendar::register(lua)?;
    #[cfg(feature = "client-wrath")]
    crate::lua_api::globals::real::wrath_barber_shop::register(lua)?;
    #[cfg(feature = "client-wrath")]
    crate::lua_api::globals::real::wrath_item_socketing::register(lua)?;
    #[cfg(feature = "client-wrath")]
    crate::lua_api::workarounds::wrath_arena_roster::register(lua)?;
    #[cfg(feature = "client-wrath")]
    crate::lua_api::workarounds::wrath_trade_skill_filters::register(lua)?;
    #[cfg(feature = "client-wrath")]
    crate::lua_api::globals::real::wrath_auction_catalog::register(lua)?;
    lua.exec(WRATH_COMPAT_BOOTSTRAP_LUA)?;
    Ok(())
}

/// Wrath-only frame proxy for `PlayerArrowEffectFrame`, which no vendor XML creates.
#[cfg(feature = "client-wrath")]
pub fn init_wrath_only_proxies(lua: &mut rilua::Lua) -> crate::Result<()> {
    lua.exec(WRATH_COMPAT_FRAME_PROXIES_LUA)?;
    Ok(())
}

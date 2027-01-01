//! Wrath (3.3.5a) client-profile compatibility layer.
//!
//! This module is compiled for non-retail profiles that need pre-mainline
//! compatibility helpers. Retail builds never see it; Mists, Era, and
//! Anniversary reuse the shared frame-method stubs; the rest is Wrath only.
//!
//! Contents:
//! - `frame_methods` — Rust-side frame method stubs (`SetBackdropColor`,
//!   `SetBackdropBorderColor`, `IgnoreDepth`, `SetPlayerTextureHeight`) that
//!   legacy addons call directly on Frame; retail moved these to
//!   `BackdropTemplateMixin`.
//! - `backdrop` — Wrath-only frame backdrops (methods and XML `<Backdrop>`).

#[cfg(feature = "client-wrath")]
pub(crate) mod backdrop;
pub mod frame_methods;

/// Publish the globals that only 3.3.5 has.
#[cfg(feature = "client-wrath")]
pub(crate) fn init(lua: &mut rilua::Lua) -> crate::Result<()> {
    use crate::lua_api::globals::real;
    use crate::lua_api::workarounds::permanent;

    real::wrath_legacy::register_all(lua)?;
    real::wrath_legacy_lfg::register_all(lua)?;
    real::legacy_talents::register_wrath(lua)?;
    real::wrath_map_arrows::register(lua)?;
    real::wrath_calendar::register(lua)?;
    real::wrath_barber_shop::register(lua)?;
    real::wrath_item_socketing::register(lua)?;
    real::wrath_arena_teams::register_all(lua)?;
    real::wrath_raid_browser::register(lua)?;
    real::wrath_server_lists::register(lua)?;
    real::wrath_auction_catalog::register(lua)?;
    permanent::wrath_absent_services::register(lua)?;
    Ok(())
}

#[cfg(all(test, feature = "client-wrath"))]
#[test]
fn wrath_quest_difficulty_fallback_absent() {
    let env = crate::lua_api::WowLuaEnv::new().expect("lua env");
    let result: String = env
        .eval(
            r#"
            if QuestDifficultyColors ~= nil then return "colors_present" end
            if QuestDifficultyHighlightColors ~= nil then return "highlight_present" end
            return "ok"
            "#,
        )
        .expect("wrath quest probe");
    assert_eq!(result, "ok");
}

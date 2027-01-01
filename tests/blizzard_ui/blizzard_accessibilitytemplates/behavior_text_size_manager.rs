//! Behavior pin for `TextSizeManager:Init()` (called inline at the bottom of
//! `TextSizeManagerGame.lua`, line 7).
//!
//! `Init()` runs unconditionally at file scope, so by the time the smoke-shape
//! closure completes, every documented Init side effect must already be visible
//! on `_G.TextSizeManager`:
//!
//! - `self.registeredObjects = {}` (initial empty registry)
//! - `self.defaultScaleWeight = 0.5`
//! - `self:SetCVarNames("userFontScale", "userFontScaleGlue")` configures both screen CVars
//! - `self:SetMinimumScale(0.8)` ⇒ `GetMinimumScale() == math.max(0.8, 0.5) == 0.8`
//! - `self:BuildFonts()` ⇒ `self.fonts` holds each font with `canBeUserScaled`
//! - `CVarCallbackRegistry:RegisterCallback("userFontScale", CVarChangedCB)`
//!   ⇒ `CVarCallbackRegistry:HasRegistrantsForEvent("userFontScale")` is true
//!
//! The `EventUtil.ContinueAfterAllEvents(..., GetInitialUpdateEvents())` line
//! at the end of `Init()` is intentionally NOT asserted here — the deferred
//! `UpdateFonts()` call is queued against `VARIABLES_LOADED`, an event that
//! hasn't fired during a smoke load, so the eventual `SetTextScale` side
//! effects are not yet observable.

use crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape;

const ROOT: &str = "Blizzard_AccessibilityTemplates";

#[cfg(not(classic_client_api))]
fn assert_two_font_scale_cvars(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    let cvar_names: Vec<String> = env
        .eval("return TextSizeManager:GetCVarNames()")
        .expect("failed to probe TextSizeManager:GetCVarNames()");
    assert_eq!(
        cvar_names,
        vec!["userFontScale".to_string(), "userFontScaleGlue".to_string()],
        "Init() must configure both game and glue font-scale CVars"
    );

    let read_cvar_name: String = env
        .eval("return TextSizeManager:GetReadCVarName()")
        .expect("failed to probe TextSizeManager:GetReadCVarName()");
    assert_eq!(
        read_cvar_name, "userFontScale",
        "Game TextSizeManager must read userFontScale first"
    );
}

#[test]
fn init_seeds_text_size_manager_state() {
    with_blizzard_addon_smoke_shape(&[ROOT], &[], |env, _loaded| {
        let registered_objects_type: String = env
            .eval("return type(TextSizeManager.registeredObjects)")
            .expect("failed to probe TextSizeManager.registeredObjects type");
        assert_eq!(
            registered_objects_type, "table",
            "Init() must initialise `registeredObjects = {{}}` before any \
             RegisterObject call lands. Got `{registered_objects_type}`."
        );

        let default_scale_weight: f64 = env
            .eval("return TextSizeManager.defaultScaleWeight")
            .expect("failed to probe TextSizeManager.defaultScaleWeight");
        assert_eq!(
            default_scale_weight, 0.5,
            "Init() pins `defaultScaleWeight = 0.5` (used by GetWeightedScale \
             when registrationInfo.scaleWeight is absent)."
        );

        #[cfg(classic_client_api)]
        assert_eq!(
            env.eval::<String>("return TextSizeManager:GetCVarName()")
                .expect("failed to probe TextSizeManager:GetCVarName()"),
            "userFontScale",
            "The Classic manager has one CVar"
        );
        #[cfg(not(classic_client_api))]
        assert_two_font_scale_cvars(env);

        let minimum_scale: f64 = env
            .eval("return TextSizeManager:GetMinimumScale()")
            .expect("failed to probe TextSizeManager:GetMinimumScale()");
        assert_eq!(
            minimum_scale, 0.8,
            "Init() calls `SetMinimumScale(0.8)`; the setter clamps via \
             math.max(scale, 0.5), so the visible value is 0.8."
        );

        env.exec(
            r#"
            local entry = TextSizeManager.fonts.UserScaledFontBody
            assert(entry and entry.object == UserScaledFontBody and entry.baseHeight > 0)
            assert(TextSizeManager.fonts.GameFontNormal == nil)
            "#,
        )
        .expect("BuildFonts lists the fonts that the player can scale");
    });
}

#[test]
fn init_registers_user_font_scale_cvar_callback() {
    with_blizzard_addon_smoke_shape(&[ROOT], &[], |env, _loaded| {
        let has_registrants: bool = env
            .eval("return CVarCallbackRegistry:HasRegistrantsForEvent(\"userFontScale\")")
            .expect("failed to probe CVarCallbackRegistry:HasRegistrantsForEvent");
        assert!(
            has_registrants,
            "Init() must register the local `CVarChangedCB` against \
             CVarCallbackRegistry for the \"userFontScale\" CVar — without \
             this, slider changes never propagate to UpdateFonts/SetTextScale \
             and registered UserScaledElement consumers stop rescaling."
        );
    });
}

/// The text size setting changes the text that uses such a font.
#[test]
fn the_text_size_setting_scales_text() {
    with_blizzard_addon_smoke_shape(&[ROOT], &[], |env, _loaded| {
        env.exec(
            r#"
            local text = UIParent:CreateFontString(nil, 'ARTWORK', 'UserScaledFontBody')
            local fixed = UIParent:CreateFontString(nil, 'ARTWORK', 'GameFontNormal')
            local base, same = select(2, text:GetFont()), select(2, fixed:GetFont())
            SetCVar('userFontScale', 1.5)
            TextSizeManager:UpdateFonts()
            local now = select(2, text:GetFont())
            assert(math.abs(now - base * 1.5) < 0.01, base .. ' ' .. now)
            assert(select(2, fixed:GetFont()) == same)
            "#,
        )
        .unwrap();
    });
}

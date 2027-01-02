#![cfg(feature = "client-wowforever")]

use crate::common::blizzard_addon_harness::with_blizzard_addon_glue_smoke_shape_in_dir;

#[test]
fn glue_text_size_manager_scales_registered_frames_from_cvar_storage() {
    with_blizzard_addon_glue_smoke_shape_in_dir(
        &wow_ui_sim::client_profile::blizzard_ui_addons_dir(),
        &["Blizzard_AccessibilityTemplates"],
        &[],
        |env, loaded| {
            assert!(
                loaded
                    .iter()
                    .any(|name| name == "Blizzard_AccessibilityTemplates")
            );
            let errors_before = env.state().borrow().lua_errors.len();
            env.exec(GLUE_SCALE_PROBE)
                .expect("original glue TextSizeManager should scale registered frames");
            assert_eq!(
                env.state().borrow().lua_errors.len(),
                errors_before,
                "text-scaled frame creation and updates should not record Lua errors"
            );
        },
    );
}

// Clean-room 2026-12-20 item 11 confirms the Forever glue registration.
// The `1.390000` default text is INFERRED from the six-decimal float convention:
// data/third-party/warcraft-wiki/patch-api/sources/12.1.0-api-changes.wikitext:1333 has userFontScaleGlue
// default=1.390000, and :1322 shows the general float default format.
const GLUE_SCALE_PROBE: &str = r#"
    assert(TextSizeManager:GetReadCVarName() == 'userFontScaleGlue')
    assert(TextSizeManager:GetSettingDefaultValue() == 1.39)
    local frame = CreateFrame('Frame', nil, nil, 'UserScaledFrameTemplate')
    assert(TextSizeManager.registeredObjects[frame] == frame)
    frame.baseWidth = 120
    frame.baseHeight = 24

    local function assertScale(scale)
        assert(TextSizeManager:GetScale() == scale)
        TextSizeManager:UpdateObject(frame)
        assert(math.abs(frame:GetWidth() - 120 * scale) < 0.001)
        assert(math.abs(frame:GetHeight() - 24 * scale) < 0.001)
    end

    assertScale(1.39)
    C_CVar.SetTempCVar('userFontScaleGlue', '1.5')
    assert(C_CVar.GetCVarDefault('userFontScaleGlue') == '1.390000')
    assertScale(1.5)
    C_CVar.RemoveTempCVar('userFontScaleGlue')
    assertScale(1.39)
"#;

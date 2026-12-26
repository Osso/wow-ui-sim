use crate::common;

use wow_ui_sim::lua_api::WowLuaEnv;

fn clear_dirty(env: &WowLuaEnv) {
    let _ = env.state().borrow().widgets.take_render_dirty_with_ids();
    env.state().borrow_mut().widgets.drain_rect_dirty();
}

fn assert_no_visual_dirty(env: &WowLuaEnv, context: &str) {
    let (dirty_mask, dirty_ids) = env.state().borrow().widgets.take_render_dirty_with_ids();
    let dirty_ids = dirty_ids.unwrap_or_default();
    assert_eq!(
        dirty_mask, 0,
        "{context}: visual dirty mask should stay zero"
    );
    assert!(
        dirty_ids.is_empty(),
        "{context}: visual dirty ids should stay empty, got {:?}",
        dirty_ids
    );
}

fn assert_no_rect_dirty(env: &WowLuaEnv, context: &str) {
    let dirty_ids = env.state().borrow_mut().widgets.drain_rect_dirty();
    assert!(
        dirty_ids.is_empty(),
        "{context}: rect dirty ids should stay empty, got {:?}",
        dirty_ids
    );
}

fn frame_id_by_name(env: &WowLuaEnv, name: &str) -> u64 {
    env.state()
        .borrow()
        .widgets
        .get_id_by_name(name)
        .unwrap_or_else(|| panic!("frame {name} should exist"))
}

#[test]
fn set_alpha_same_value_is_a_true_noop() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.exec(
            r#"
            local frame = CreateFrame("Frame", "NoopAlphaFrame", UIParent)
            local child = CreateFrame("Frame", "NoopAlphaChild", frame)
            frame:SetAlpha(1)
            "#,
        )
        .expect("initial alpha setup should succeed");

        clear_dirty(&env);

        env.exec(r#"NoopAlphaFrame:SetAlpha(1)"#)
            .expect("same-value SetAlpha should succeed");

        assert_no_visual_dirty(&env, "SetAlpha(1) on alpha=1");
        assert_no_rect_dirty(&env, "SetAlpha(1) on alpha=1");
    }
}

#[test]
fn set_alpha_out_of_range_preserves_unchanged_render_state() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.exec(
            r#"
            local frame = CreateFrame("Frame", "NoopAlphaClampedFrame", UIParent)
            frame:SetAlpha(1)
            "#,
        )
        .expect("initial clamped alpha setup should succeed");

        clear_dirty(&env);

        let result = env.exec(r#"NoopAlphaClampedFrame:SetAlpha(2)"#);
        let modern_profile = matches!(
            wow_ui_sim::client_profile::ACTIVE,
            wow_ui_sim::client_profile::ClientProfile::Retail
                | wow_ui_sim::client_profile::ClientProfile::Ptr
        );
        if modern_profile {
            assert!(result.is_err(), "modern SetAlpha should reject invalid range");
        } else {
            result.expect("legacy clamped SetAlpha should succeed");
        }

        assert_no_visual_dirty(&env, "SetAlpha(2) on alpha=1");
        assert_no_rect_dirty(&env, "SetAlpha(2) on alpha=1");
    }
}

#[test]
fn set_alpha_real_change_marks_parent_and_child_visual_dirty() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.exec(
            r#"
            local frame = CreateFrame("Frame", "NoopAlphaDirtyFrame", UIParent)
            local child = CreateFrame("Frame", "NoopAlphaDirtyChild", frame)
            frame:SetAlpha(1)
            "#,
        )
        .expect("initial alpha dirty setup should succeed");

        let frame_id = frame_id_by_name(&env, "NoopAlphaDirtyFrame");
        let child_id = frame_id_by_name(&env, "NoopAlphaDirtyChild");

        clear_dirty(&env);

        env.exec(r#"NoopAlphaDirtyFrame:SetAlpha(0.5)"#)
            .expect("changed SetAlpha should succeed");

        let (dirty_mask, dirty_ids) = env.state().borrow().widgets.take_render_dirty_with_ids();
        let dirty_ids = dirty_ids.unwrap_or_default();
        assert_ne!(dirty_mask, 0, "SetAlpha value change should dirty at least one strata");
        assert!(
            dirty_ids.contains(&frame_id),
            "SetAlpha value change should dirty the parent frame"
        );
        assert!(
            dirty_ids.contains(&child_id),
            "SetAlpha value change should dirty child effective alpha too"
        );
    }
}

#[test]
fn empty_and_absent_text_do_not_require_a_redraw() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        "EmptyLabel = UIParent:CreateFontString(nil, 'ARTWORK'); EmptyLabel:SetSize(120, 20); EmptyLabel:SetText(nil)",
    )
    .unwrap();
    for text in ["''", "nil"] {
        clear_dirty(&env);
        env.exec(&format!("EmptyLabel:SetText({text})")).unwrap();
        assert_no_visual_dirty(&env, text);
    }
}

#[test]
fn set_text_same_value_is_a_true_noop() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.exec(
            r#"
            local frame = CreateFrame("Frame", "NoopTextFrame", UIParent)
            local text = frame:CreateFontString("NoopTextFontString", "ARTWORK")
            text:SetWidth(120)
            text:SetHeight(20)
            text:SetText("Hello")
            "#,
        )
        .expect("initial text setup should succeed");

        clear_dirty(&env);

        env.exec(r#"NoopTextFontString:SetText("Hello")"#)
            .expect("same-value SetText should succeed");

        assert_no_visual_dirty(&env, "SetText(\"Hello\") on identical text");
        assert_no_rect_dirty(&env, "SetText(\"Hello\") on identical text");
    }
}

#[test]
fn set_formatted_text_same_value_is_a_true_noop() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.exec(
            r#"
            local frame = CreateFrame("Frame", "NoopFormattedFrame", UIParent)
            local text = frame:CreateFontString("NoopFormattedFontString", "ARTWORK")
            text:SetWidth(120)
            text:SetHeight(20)
            text:SetFormattedText("%dm", 60)
            "#,
        )
        .expect("initial formatted text setup should succeed");

        clear_dirty(&env);

        env.exec(r#"NoopFormattedFontString:SetFormattedText("%dm", 60)"#)
            .expect("same-value SetFormattedText should succeed");

        assert_no_visual_dirty(&env, "SetFormattedText(%dm, 60) on identical output");
        assert_no_rect_dirty(&env, "SetFormattedText(%dm, 60) on identical output");
    }
}

#[test]
fn set_formatted_text_same_value_with_overridden_format_still_calls_format_and_stays_clean() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.exec(
            r#"
            local frame = CreateFrame("Frame", "NoopFormattedOverrideFrame", UIParent)
            local text = frame:CreateFontString("NoopFormattedOverrideFontString", "ARTWORK")
            text:SetWidth(120)
            text:SetHeight(20)
            text:SetFormattedText("%dm", 60)

            local original_format = format
            _G.__noop_format_calls = 0
            format = function(...)
                _G.__noop_format_calls = _G.__noop_format_calls + 1
                return original_format(...)
            end
            "#,
        )
        .expect("formatted override setup should succeed");

        clear_dirty(&env);

        env.exec(r#"NoopFormattedOverrideFontString:SetFormattedText("%dm", 60)"#)
            .expect("same-value SetFormattedText with override should succeed");

        let format_calls = env
            .eval::<f64>(r#"return _G.__noop_format_calls"#)
            .expect("format call counter should be readable");
        assert_eq!(
            format_calls as u32, 1,
            "SetFormattedText should still dispatch through overridden format()"
        );
        assert_no_visual_dirty(
            &env,
            "SetFormattedText(%dm, 60) with overridden format on identical output",
        );
        assert_no_rect_dirty(
            &env,
            "SetFormattedText(%dm, 60) with overridden format on identical output",
        );
    }
}

#[test]
fn set_point_same_value_is_a_true_noop() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.exec(
            r#"
            local frame = CreateFrame("Frame", "NoopPointFrame", UIParent)
            frame:SetPoint("CENTER", UIParent, "CENTER", 10, 20)
            "#,
        )
        .expect("initial point setup should succeed");

        clear_dirty(&env);

        env.exec(r#"NoopPointFrame:SetPoint("CENTER", UIParent, "CENTER", 10, 20)"#)
            .expect("same-value SetPoint should succeed");

        assert_no_visual_dirty(&env, "SetPoint on identical anchor");
        assert_no_rect_dirty(&env, "SetPoint on identical anchor");
    }
}

#[test]
fn set_point_same_value_implicit_parent_form_is_a_true_noop() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.exec(
            r#"
            local frame = CreateFrame("Frame", "NoopPointImplicitFrame", UIParent)
            frame:SetPoint("CENTER", 10, 20)
            "#,
        )
        .expect("initial implicit point setup should succeed");

        clear_dirty(&env);

        env.exec(r#"NoopPointImplicitFrame:SetPoint("CENTER", 10, 20)"#)
            .expect("same-value implicit SetPoint should succeed");

        assert_no_visual_dirty(&env, "SetPoint implicit-parent form on identical anchor");
        assert_no_rect_dirty(&env, "SetPoint implicit-parent form on identical anchor");
    }
}

#[test]
fn set_font_object_same_value_is_a_true_noop() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.exec(
            r#"
            local frame = CreateFrame("Frame", "NoopFontObjectFrame", UIParent)
            local text = frame:CreateFontString("NoopFontObjectString", "ARTWORK")
            text:SetFontObject("GameFontNormalMed1")
            "#,
        )
        .expect("initial font object setup should succeed");

        clear_dirty(&env);

        env.exec(r#"NoopFontObjectString:SetFontObject("GameFontNormalMed1")"#)
            .expect("same-value SetFontObject should succeed");

        assert_no_visual_dirty(&env, "SetFontObject on identical font snapshot");
        assert_no_rect_dirty(&env, "SetFontObject on identical font snapshot");
    }
}

#[test]
fn set_font_object_same_table_reference_is_a_true_noop() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.exec(
            r#"
            local frame = CreateFrame("Frame", "NoopFontObjectTableFrame", UIParent)
            local text = frame:CreateFontString("NoopFontObjectTableString", "ARTWORK")
            local font_obj = GameFontNormalMed1
            text:SetFontObject(font_obj)
            _G.__noop_font_object_table_ref = font_obj
            "#,
        )
        .expect("initial font object table setup should succeed");

        clear_dirty(&env);

        env.exec(r#"NoopFontObjectTableString:SetFontObject(__noop_font_object_table_ref)"#)
            .expect("same-table SetFontObject should succeed");

        assert_no_visual_dirty(&env, "SetFontObject on identical font table ref");
        assert_no_rect_dirty(&env, "SetFontObject on identical font table ref");
    }
}

#[test]
fn set_font_object_equivalent_snapshot_different_table_is_a_true_noop() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.exec(
            r#"
            local frame = CreateFrame("Frame", "NoopFontObjectSnapshotFrame", UIParent)
            local text = frame:CreateFontString("NoopFontObjectSnapshotString", "ARTWORK")
            text:SetFontObject(GameFontNormalMed1)

            local copy = {}
            for k, v in pairs(GameFontNormalMed1) do
                copy[k] = v
            end
            _G.__noop_font_object_snapshot_copy = copy
            "#,
        )
        .expect("font object snapshot setup should succeed");

        clear_dirty(&env);

        env.exec(r#"NoopFontObjectSnapshotString:SetFontObject(__noop_font_object_snapshot_copy)"#)
            .expect("equivalent snapshot SetFontObject should succeed");

        let stored_copy = env
            .eval::<bool>(
                r#"return NoopFontObjectSnapshotString:GetFontObject() == __noop_font_object_snapshot_copy"#,
            )
            .expect("font object identity check should succeed");
        assert!(
            stored_copy,
            "font object store should accept replacement table reference"
        );
        assert_no_visual_dirty(&env, "SetFontObject on equivalent snapshot table");
        assert_no_rect_dirty(&env, "SetFontObject on equivalent snapshot table");
    }
}

#[test]
fn set_shown_same_value_is_a_true_noop() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.exec(
            r#"
            local frame = CreateFrame("Frame", "NoopShownFrame", UIParent)
            frame:Hide()
            frame:Show()
            "#,
        )
        .expect("initial shown-state setup should succeed");

        clear_dirty(&env);

        env.exec(r#"NoopShownFrame:SetShown(true)"#)
            .expect("same-value SetShown should succeed");

        assert_no_visual_dirty(&env, "SetShown(true) on shown frame");
        assert_no_rect_dirty(&env, "SetShown(true) on shown frame");
    }
}

#[test]
fn set_vertex_color_same_value_is_a_true_noop() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.exec(
            r#"
            local frame = CreateFrame("Frame", "NoopVertexColorFrame", UIParent)
            local texture = frame:CreateTexture("NoopVertexColorTexture", "ARTWORK")
            texture:SetVertexColor(0.5, 0.6, 0.7, 0.8)
            "#,
        )
        .expect("initial vertex color setup should succeed");

        clear_dirty(&env);

        env.exec(r#"NoopVertexColorTexture:SetVertexColor(0.5, 0.6, 0.7, 0.8)"#)
            .expect("same-value SetVertexColor should succeed");

        assert_no_visual_dirty(&env, "SetVertexColor on identical rgba");
        assert_no_rect_dirty(&env, "SetVertexColor on identical rgba");
    }
}

const NOOP_ATLAS_SETUP: &str = r#"
    local button = CreateFrame("Button", "NoopAtlasButton", UIParent)
    button:SetSize(40, 40)
    button:SetPoint("CENTER")
    NoopAtlas = button:CreateTexture("NoopAtlasTexture", "ARTWORK")
    NoopAtlas:SetPoint("CENTER")
    button.NormalTexture = NoopAtlas
    NoopAtlas:SetAtlas("common-button-tertiary-normal", true)
"#;

const SAME_ATLAS: &str = r#"NoopAtlas:SetAtlas("common-button-tertiary-normal", true)"#;

fn atlas_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.exec(NOOP_ATLAS_SETUP)
        .expect("atlas setup should succeed");
    env
}

fn dirty_frames(env: &WowLuaEnv) -> Vec<u64> {
    let (_, ids) = env.state().borrow().widgets.take_render_dirty_with_ids();
    ids.unwrap_or_default().into_iter().collect()
}

#[test]
fn set_atlas_same_call_is_a_true_noop() {
    test_timeout! {
        let env = atlas_env();
        for call in [
            SAME_ATLAS,
            r#"NoopAtlas:SetAtlas("sim-missing-atlas")"#,
            "NoopAtlas:SetAtlas(nil)",
        ] {
            env.exec(call).expect("first SetAtlas should succeed");
            clear_dirty(&env);
            env.exec(call).expect("same SetAtlas should succeed");
            assert_no_visual_dirty(&env, call);
            assert_no_rect_dirty(&env, call);
        }
    }
}

#[test]
fn set_atlas_after_each_single_change_draws_the_texture_again() {
    test_timeout! {
        for change in [
            "NoopAtlas:SetTexCoord(0, 0.5, 0, 0.5)",
            r#"NoopAtlas:SetTexture("Interface\\Buttons\\WHITE8X8")"#,
            r#"NoopAtlas:SetAtlas("checkbox-minimal")"#,
            "NoopAtlas:SetSize(7, 9)",
            "NoopAtlas:SetTextureSliceMargins(1, 2, 3, 4)",
            "NoopAtlas:SetTextureSliceMode(1)",
        ] {
            let env = atlas_env();
            let texture = frame_id_by_name(&env, "NoopAtlasTexture");
            env.exec(change).expect("texture change should succeed");
            clear_dirty(&env);
            env.exec(SAME_ATLAS).expect("SetAtlas should succeed");
            assert!(dirty_frames(&env).contains(&texture), "SetAtlas after {change}");
        }
    }
}

#[test]
fn set_atlas_draws_again_for_a_new_wrap_mode_and_a_dropped_secret_flag() {
    test_timeout! {
        let env = atlas_env();
        let texture = frame_id_by_name(&env, "NoopAtlasTexture");
        let mirror =
            r#"NoopAtlas:SetAtlas("common-button-tertiary-normal", true, nil, nil, "MIRROR")"#;
        clear_dirty(&env);
        env.exec(mirror).expect("SetAtlas with a wrap mode should succeed");
        assert!(dirty_frames(&env).contains(&texture), "new wrap mode");
        env.exec(mirror).expect("same wrap mode should succeed");
        assert_no_visual_dirty(&env, "SetAtlas with the same wrap mode");

        let set_secret = |secret| {
            let mut state = env.state().borrow_mut();
            state.widgets.get_mut(texture).unwrap().secret_texture = secret;
        };
        set_secret(true);
        env.exec(mirror).expect("plain SetAtlas should succeed");
        assert!(dirty_frames(&env).contains(&texture), "dropped secret flag");
    }
}

#[test]
fn set_atlas_draws_the_button_again_only_for_a_new_slot_texture() {
    test_timeout! {
        let env = atlas_env();
        let button = frame_id_by_name(&env, "NoopAtlasButton");
        clear_dirty(&env);
        env.exec(r#"NoopAtlas:SetAtlas("checkbox-minimal", true)"#)
            .expect("another atlas should succeed");
        assert!(dirty_frames(&env).contains(&button), "new slot texture");
        env.exec("NoopAtlas:SetAtlas(nil)").expect("clear should succeed");
        assert!(dirty_frames(&env).contains(&button), "emptied slot");
    }
}

#[test]
fn set_atlas_with_only_a_new_size_draws_the_texture_and_a_mask_again() {
    test_timeout! {
        let env = atlas_env();
        env.exec(
            r#"
            NoopMask = NoopAtlasButton:CreateMaskTexture("NoopAtlasMask")
            NoopMask:SetPoint("CENTER")
            NoopMask:SetAtlas("common-button-tertiary-normal", true)
            "#,
        )
        .expect("mask setup should succeed");
        for (global, name) in [("NoopAtlas", "NoopAtlasTexture"), ("NoopMask", "NoopAtlasMask")] {
            let id = frame_id_by_name(&env, name);
            env.exec(&format!("{global}:SetSize(7, 9)")).expect("SetSize should succeed");
            clear_dirty(&env);
            env.exec(&format!(r#"{global}:SetAtlas("common-button-tertiary-normal", true)"#))
                .expect("SetAtlas should succeed");
            assert!(dirty_frames(&env).contains(&id), "{name}: visual mark");
            let rects = env.state().borrow_mut().widgets.drain_rect_dirty();
            assert!(rects.contains(&id), "{name}: rect mark");
        }
    }
}

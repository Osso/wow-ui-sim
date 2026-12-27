use wow_ui_sim::lua_api::WowLuaEnv;

/// `NORMAL_FONT_COLOR`: GlobalColor row 1 is `ffffd200` on Retail, PTR and Forever and
/// `ffffd100` on Mists, Era and Anniversary; Wrath `Constants.lua` has g = 0.82.
const NORMAL_GREEN: i64 = if wow_ui_sim::client_profile::ACTIVE.shares_retail_12_api() {
    210
} else {
    209
};

#[test]
fn a_color_constant_that_the_client_does_not_define_is_nil() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        for _, name in ipairs({ "UNKNOWN_PROBE_COLOR", "UNKNOWN_COLOR_PROBE" }) do
            assert(_G[name] == nil, name)
            assert(rawget(_G, name) == nil, name .. " was created by the read")
        end
        assert(UNKNOWN_PROBE_COLOR == nil)
        "#,
    )
    .unwrap();
}

/// `|cnNAME:` markup reads the client row (clean-room answer 178), so the name
/// resolves before `Color.lua` has made the Lua global.
/// Wrath reads the Lua constant instead, and has no evidence for `|cn`.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn color_markup_before_color_lua_has_the_row_color() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("GameTooltip:AddLine('|cnGREEN_FONT_COLOR:Season 1|r', 0.5, 0.25, 0.125)")
        .unwrap();
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let line = &state.tooltips.get(&id).unwrap().lines[0];
    let segments: Vec<_> = line
        .left_segments
        .iter()
        .map(|segment| (segment.text.as_str(), segment.color))
        .collect();
    // VERIFIED (`c_ui_color.rs`): Forever divides the byte, the other clients multiply it.
    let green = if cfg!(feature = "client-wowforever") {
        25.0 / 255.0
    } else {
        25.0 * (1.0 / 255.0_f32)
    };
    let color = wow_ui_sim::widget::Color::rgb(green, 1.0, green);
    assert_eq!(segments, [("Season 1", Some(color))]);
}

/// Rows that only the 12.1.7 table has; the PTR gamepad and profession files read them.
#[cfg(feature = "client-ptr")]
#[test]
fn ptr_has_the_colors_of_its_own_rows() {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_color_globals(&env);
    env.exec(
        r#"
        assert(SCRIBE_POINTS_COLOR:GenerateHexColor() == "ff69ebdd")
        assert(GAMEPAD_SMARTNAV_CURSOR_COLOR:GenerateHexColor() == "ffffe600")
        "#,
    )
    .unwrap();
}

#[test]
fn color_globals_register_format_and_equality_methods() {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_color_globals(&env);

    let methods_ok: bool = env
        .eval(&format!(
            r#"
            local color, hex = NORMAL_FONT_COLOR, "ffff{NORMAL_GREEN:02x}00"
            return color:GenerateHexColor() == hex
                and color:WrapTextInColorCode("Ready") == "|c" .. hex .. "Ready|r"
                and color:IsRGBEqualTo(NORMAL_FONT_COLOR)
                and color:IsEqualTo(NORMAL_FONT_COLOR)
            "#
        ))
        .unwrap();

    assert!(methods_ok);
}

#[test]
fn create_color_exposes_byte_channel_methods() {
    let env = WowLuaEnv::new().unwrap();

    let channels: (i64, i64, i64, i64, String) = env
        .eval(
            r#"
            local color = CreateColor(0.5, 0.25, 1.0, 0.1)
            local r, g, b = color:GetRGBAsBytes()
            local _, _, _, a = color:GetRGBAAsBytes()
            return r, g, b, a, color:GenerateHexColorNoAlpha()
            "#,
        )
        .unwrap();

    assert_eq!(channels, (128, 64, 255, 26, "8040FF".to_string()));
}

#[test]
fn rust_created_color_tables_expose_byte_channel_methods() {
    let env = WowLuaEnv::new().unwrap();

    let channels: (i64, i64, i64, i64, String) = env
        .eval(
            r#"
            local color = ITEM_QUALITY_COLORS[Enum.ItemQuality.Legendary].color
            local r, g, b = color:GetRGBAsBytes()
            local _, _, _, a = color:GetRGBAAsBytes()
            return r, g, b, a, color:GenerateHexColorNoAlpha()
            "#,
        )
        .unwrap();

    assert_eq!(channels, (255, 128, 0, 255, "FF8000".to_string()));
}

#[test]
fn item_quality_colors_include_color_objects_for_all_retail_qualities() {
    let env = WowLuaEnv::new().unwrap();

    let quality: (String, String, f64, f64, f64) = env
        .eval(
            r#"
            local legendary = ITEM_QUALITY_COLORS[Enum.ItemQuality.Legendary]
            local r, g, b = legendary.color:GetRGB()
            return legendary.hex, legendary.color:GenerateHexColor(), r, g, b
            "#,
        )
        .unwrap();

    assert_eq!(
        quality,
        (
            "|cffff8000".to_string(),
            "ffff7f00".to_string(),
            1.0,
            0.5,
            0.0
        )
    );
}

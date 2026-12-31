use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn texture_scalar_alpha_is_shared_by_alpha_and_vertex_setters() {
    // Item 49(e): GetVertexColor reads scalar alpha (0x1407bce5c / 0x140882fbc).
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local t = CreateFrame('Frame'):CreateTexture()
            local half = 0.501960813999176
            local quarter = 0.250980406999588
            t:SetAlpha(0.5 - 2^-32)
            assert(t:GetAlpha() == half, 'SetAlpha must narrow, round and decode byte 128')
            local r, g, b, a = t:GetVertexColor()
            assert(r == 1 and g == 1 and b == 1 and a == half, 'default RGB shares scalar alpha')
            t:SetVertexColor(0.2, 0.4, 0.6, 0.25)
            assert(t:GetAlpha() == quarter, 'vertex alpha must replace the scalar with byte 64')
            t:SetAlpha(0.5)
            assert(t:GetAlpha() == half, 'SetAlpha must replace vertex alpha')
            t:SetVertexColor(1, 0, 0)
            assert(t:GetAlpha() == half, 'omitted vertex alpha must preserve byte 128')
            t:SetVertexColor({ r = 0, g = 1, b = 0 })
            assert(t:GetAlpha() == half, 'an RGB table must preserve byte 128 too')
            "#,
        )
        .unwrap();
}

#[test]
fn texture_alpha_setters_clamp_after_narrowing() {
    // clean-room 2026-12-20 item 23
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local t = CreateFrame('Frame'):CreateTexture()
            local function check(setter, input, expected)
                t:SetAlpha(0.5)
                setter(input)
                assert(t:GetAlpha() == expected, tostring(input) .. ': ' .. tostring(t:GetAlpha()))
            end
            local setAlpha = function(a) t:SetAlpha(a) end
            local setVertexAlpha = function(a) t:SetVertexColor(1, 1, 1, a) end
            for _, setter in ipairs({setAlpha, setVertexAlpha}) do
                check(setter, 0/0, 0)
                check(setter, -1e100, 0)
                check(setter, 1e100, 1)
                check(setter, 0.1, 0.10196079313755035)
            end
            "#,
        )
        .unwrap();
}

#[test]
fn texture_gradient_preserves_its_endpoints_and_reports_full_scalar_alpha() {
    // clean-room 2026-12-20 item 23
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local t = CreateFrame('Frame'):CreateTexture('GradientAlphaProbe')
        t:SetAlpha(0.4)
        assert(math.abs(t:GetAlpha() - 0.4) < 0.001, 'scalar alpha prerequisite')
        t:SetGradient('HORIZONTAL', { r = 1, g = 0, b = 0, a = 0.2 }, { r = 0, g = 1, b = 0, a = 0.8 })
        t:SetAlpha(0)
        assert(t:GetAlpha() == 1, 'SetAlpha must not leave gradient mode')
        "#,
    )
    .unwrap();
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("GradientAlphaProbe").unwrap();
    let frame = state.widgets.get(id).unwrap();
    let gradient = frame.gradient.as_ref().unwrap();
    assert_eq!(gradient.min_color.a.to_bits(), 0x3e4c_ccce);
    assert_eq!(gradient.max_color.a.to_bits(), 0x3f4c_ccce);
}

#[test]
fn a_gradient_replaces_the_vertex_color() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local t = CreateFrame('Frame'):CreateTexture()
            t:SetVertexColor(0.2, 0.4, 0.6, 0.8)
            t:SetGradient('VERTICAL', { r = 1, g = 0, b = 0, a = 1 }, { r = 0, g = 1, b = 0, a = 1 })
            local r, g, b, a = t:GetVertexColor()
            assert(r == 1 and g == 1 and b == 1 and a == 1)
            "#,
        )
        .unwrap();
}

#[test]
fn texture_vertex_color_leaves_gradient_mode() {
    // clean-room 2026-12-20 item 23
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local t = CreateFrame('Frame'):CreateTexture()
            local a, b = { r = 1, g = 0, b = 0, a = 0.2 }, { r = 0, g = 1, b = 0, a = 0.8 }
            t:SetGradient('HORIZONTAL', a, b)
            t:SetVertexColor(1, 0, 0, 0.5)
            assert(t:GetAlpha() == 0.501960813999176, 'explicit vertex alpha leaves gradient mode')
            t:SetGradient('HORIZONTAL', a, b)
            t:SetVertexColor(1, 0, 0)
            assert(t:GetAlpha() == 1, 'omitted alpha must write byte 255 when leaving gradient mode')
            t:SetAlpha(0.5)
            assert(t:GetAlpha() == 0.501960813999176, 'omitted vertex alpha also leaves gradient mode')
            "#,
        )
        .unwrap();
}

#[test]
fn texture_gradient_rejects_values_outside_finite_float32() {
    // clean-room 2026-12-20 item 23
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local t = CreateFrame('Frame'):CreateTexture()
            local a = { r = 1, g = 0, b = 0, a = 0.2 }
            local b = { r = 0, g = 1, b = 0, a = 0.8 }
            t:SetAlpha(0.5)
            for _, invalid in ipairs({0/0, math.huge, -math.huge, 1e100, -1e100}) do
                b.a = invalid
                assert(not pcall(t.SetGradient, t, 'HORIZONTAL', a, b), 'accepted ' .. tostring(invalid))
                assert(t:GetAlpha() == 0.501960813999176, 'rejection changed the mode or scalar')
            end
            "#,
        )
        .unwrap();
}

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn texture_scalar_alpha_is_shared_by_alpha_and_vertex_setters() {
    // clean-room 2026-12-20 item 23
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local t = CreateFrame('Frame'):CreateTexture()
            local function expectAlpha(expected, step)
                local actual = t:GetAlpha()
                assert(math.abs(actual - expected) < 0.001, step .. ': got ' .. tostring(actual))
            end
            t:SetAlpha(0.2)
            expectAlpha(0.2, 'SetAlpha')
            t:SetVertexColor(0.2, 0.4, 0.6, 0.8)
            expectAlpha(0.8, 'SetVertexColor')
            t:SetAlpha(0.2)
            expectAlpha(0.2, 'SetAlpha replaces the vertex alpha')
            t:SetVertexColor(0.2, 0.4, 0.6, 0.8)
            expectAlpha(0.8, 'SetVertexColor replaces the scalar again')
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
        local texture = CreateFrame('Frame'):CreateTexture('GradientAlphaProbe')
        texture:SetAlpha(0.4)
        assert(math.abs(texture:GetAlpha() - 0.4) < 0.001, 'scalar alpha prerequisite')
        texture:SetGradient('HORIZONTAL', CreateColor(1, 0, 0, 0.2), CreateColor(0, 1, 0, 0.8))
        assert(texture:GetAlpha() == 1, 'gradient scalar alpha: ' .. tostring(texture:GetAlpha()))
        "#,
    )
    .unwrap();
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("GradientAlphaProbe").unwrap();
    let gradient = state.widgets.get(id).unwrap().gradient.as_ref().unwrap();
    assert_eq!((gradient.min_color.a, gradient.max_color.a), (0.2, 0.8));
}

//! Heartbeat layout resolution for frames that differ only in visibility.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn bool_expr(env: &WowLuaEnv, expr: &str) -> bool {
    env.eval::<bool>(&format!("return {expr}")).unwrap()
}

fn frame_env(setup: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(1024.0, 768.0);
    env.exec(setup).unwrap();
    env
}

fn cached_rect(env: &WowLuaEnv, name: &str) -> (wow_ui_sim::LayoutRect, bool) {
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name(name).unwrap();
    let frame = state.widgets.get(id).unwrap();
    (frame.layout_rect.unwrap(), frame.rect_valid)
}

fn settle_layout(env: &WowLuaEnv) {
    env.state().borrow_mut().ensure_layout_rects();
}

fn assert_immediate_invalid(env: &WowLuaEnv, label: &str) {
    assert!(
        !bool_expr(env, "ProbeImmediate"),
        "{label}: SetWidth must synchronously invalidate the rect"
    );
}

fn assert_heartbeat_result(env: &WowLuaEnv, expected: bool, label: &str) {
    env.fire_on_update(0.016).unwrap();
    assert_eq!(
        bool_expr(env, "ProbeFrame:IsRectValid()"),
        expected,
        "{label}: rect validity after heartbeat"
    );
    env.process_timers().unwrap();
    assert_eq!(
        bool_expr(env, "ProbeTimer"),
        expected,
        "{label}: timer observed rect validity"
    );
}

fn assert_show_heartbeat_result(env: &WowLuaEnv) {
    assert!(!bool_expr(env, "ProbeFrame:IsRectValid()"));
    env.fire_on_update(0.016).unwrap();
    assert!(!bool_expr(env, "ProbeFrame:IsRectValid()"));
    env.exec("ProbeFrame:Show()").unwrap();
    env.fire_on_update(0.016).unwrap();
    assert!(bool_expr(env, "ProbeFrame:IsRectValid()"));
}

#[test]
fn visible_frame_heartbeat_clears_dirty_bits() {
    let env = frame_env(
        r#"
        local f = CreateFrame('Frame', 'ProbeFrame')
        f:SetSize(100, 100)
        f:SetPoint('CENTER')
        assert(f:GetRect())
        assert(f:IsRectValid())
        f:SetWidth(200)
        ProbeImmediate = f:IsRectValid()
        C_Timer.After(0, function() ProbeTimer = f:IsRectValid() end)
        "#,
    );
    assert_immediate_invalid(&env, "visible");
    assert_heartbeat_result(&env, true, "visible");
}

#[test]
fn hidden_frame_heartbeat_keeps_dirty_bits() {
    let env = frame_env(
        r#"
        local f = CreateFrame('Frame', 'ProbeFrame')
        f:SetSize(100, 100)
        f:SetPoint('CENTER')
        assert(f:GetRect())
        assert(f:IsRectValid())
        f:Hide()
        f:SetWidth(200)
        ProbeImmediate = f:IsRectValid()
        C_Timer.After(0, function() ProbeTimer = f:IsRectValid() end)
        "#,
    );
    assert_immediate_invalid(&env, "hidden");
    assert_heartbeat_result(&env, false, "hidden");
}

#[test]
fn shown_but_invisible_frame_heartbeat_keeps_dirty_bits() {
    let env = frame_env(
        r#"
        local p = CreateFrame('Frame', 'ProbeParent')
        p:SetSize(100, 100)
        p:SetPoint('CENTER')
        local f = CreateFrame('Frame', 'ProbeFrame', p)
        f:SetAllPoints()
        assert(f:GetRect())
        assert(f:IsRectValid())
        p:Hide()
        assert(f:IsShown())
        assert(not f:IsVisible())
        f:SetWidth(200)
        ProbeImmediate = f:IsRectValid()
        C_Timer.After(0, function() ProbeTimer = f:IsRectValid() end)
        "#,
    );
    assert_immediate_invalid(&env, "shown but invisible");
    assert_heartbeat_result(&env, false, "shown but invisible");
}

#[test]
fn hidden_anchor_of_visible_frame_heartbeat_clears_dirty_bits() {
    let env = frame_env(
        r#"
        local p = CreateFrame('Frame', 'ProbeFrame')
        p:SetSize(100, 100)
        p:SetPoint('CENTER')
        p:Hide()
        local f = CreateFrame('Frame', 'ProbeChild')
        f:SetSize(50, 50)
        f:SetPoint('CENTER', p)
        assert(p:GetRect())
        assert(p:IsRectValid())
        assert(f:GetRect())
        assert(f:IsRectValid())
        assert(not p:IsVisible())
        assert(f:IsVisible())
        p:SetWidth(200)
        ProbeImmediate = p:IsRectValid()
        C_Timer.After(0, function() ProbeTimer = p:IsRectValid() end)
        "#,
    );
    assert_immediate_invalid(&env, "hidden anchor of visible frame");
    assert_heartbeat_result(&env, true, "hidden anchor of visible frame");
}

#[test]
fn hidden_frame_shown_later_becomes_valid_after_heartbeat() {
    let env = frame_env(
        r#"
        local f = CreateFrame('Frame', 'ProbeFrame')
        f:SetSize(100, 100)
        f:SetPoint('CENTER')
        assert(f:GetRect())
        f:Hide()
        f:SetWidth(200)
        "#,
    );
    assert_show_heartbeat_result(&env);
}

#[test]
fn hidden_dirty_frame_geometry_getter_still_resolves() {
    let env = frame_env(
        r#"
        local f = CreateFrame('Frame', 'ProbeFrame')
        f:SetSize(100, 100)
        f:SetPoint('CENTER')
        assert(f:GetRect())
        f:Hide()
        f:SetWidth(200)
        ProbeImmediate = f:IsRectValid()
        ProbeWidth = f:GetWidth()
        ProbeAfterGetter = f:IsRectValid()
        "#,
    );
    assert_immediate_invalid(&env, "hidden getter");
    assert!(bool_expr(&env, "ProbeAfterGetter"));
    assert_eq!(env.eval::<f64>("return ProbeWidth").unwrap(), 200.0);
}

#[test]
fn visible_dependent_of_hidden_child_scale_updates_cached_rect() {
    let env = frame_env(
        r#"
        local p = CreateFrame('Frame', 'ScaleHiddenParent', UIParent)
        p:SetSize(100, 100)
        p:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 200, -200)
        local c = CreateFrame('Frame', 'ScaleHiddenChild', p)
        c:SetSize(100, 50)
        c:SetPoint('LEFT', UIParent, 'LEFT', 50, -300)
        local v = CreateFrame('Frame', 'ScaleVisibleSibling', UIParent)
        v:SetSize(80, 40)
        v:SetPoint('LEFT', c, 'RIGHT', 0, 0)
        local control = CreateFrame('Frame', 'ScaleControl', UIParent)
        control:SetSize(100, 40)
        control:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 20, -20)
        "#,
    );
    settle_layout(&env);
    let (initial, valid) = cached_rect(&env, "ScaleVisibleSibling");
    assert!(valid);
    assert!((initial.x - 150.0).abs() < 0.01, "initial x={}", initial.x);
    env.exec(
        r#"
        ScaleHiddenParent:Hide()
        ScaleControl:Hide()
        ScaleHiddenParent:SetScale(2)
        ScaleControl:SetWidth(120)
        ImmediateHidden = ScaleHiddenParent:IsRectValid()
        "#,
    )
    .unwrap();
    assert!(!bool_expr(&env, "ImmediateHidden"));
    env.fire_on_update(0.016).unwrap();
    env.fire_on_update(0.016).unwrap();
    let (after, after_valid) = cached_rect(&env, "ScaleVisibleSibling");
    assert!(after_valid, "visible dependent must resolve by heartbeat");
    assert!(
        (after.x - 250.0).abs() < 0.01,
        "visible dependent must track scaled hidden child: x={}",
        after.x
    );
    assert!(!bool_expr(&env, "ScaleControl:IsRectValid()"));
}

#[cfg(feature = "gui")]
#[test]
fn visible_line_endpoints_resolve_hidden_dirty_target_before_render() {
    use wow_ui_sim::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
    use wow_ui_sim::render::texture::UI_SCALE;

    let env = frame_env(
        r#"
        local h = CreateFrame('Frame', 'LineHiddenTarget', UIParent)
        h:SetSize(100, 20)
        h:SetPoint('LEFT', UIParent, 'LEFT', 50, -200)
        local fixed = CreateFrame('Frame', 'LineFixedTarget', UIParent)
        fixed:SetSize(20, 20)
        fixed:SetPoint('LEFT', UIParent, 'LEFT', 300, -200)
        local line = UIParent:CreateLine('VisibleTargetLine', 'OVERLAY')
        line:SetStartPoint('RIGHT', h, 0, 0)
        line:SetEndPoint('LEFT', fixed, 0, 0)
        line:SetThickness(2)
        local control = CreateFrame('Frame', 'LineControl', UIParent)
        control:SetSize(100, 40)
        control:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 20, -20)
        "#,
    );
    settle_layout(&env);
    env.exec(
        r#"
        LineHiddenTarget:Hide()
        LineControl:Hide()
        LineHiddenTarget:SetWidth(200)
        LineControl:SetWidth(120)
        ImmediateLineTarget = LineHiddenTarget:IsRectValid()
        "#,
    )
    .unwrap();
    assert!(!bool_expr(&env, "ImmediateLineTarget"));
    env.fire_on_update(0.016).unwrap();
    assert!(
        bool_expr(&env, "LineHiddenTarget:IsRectValid()"),
        "visible line endpoint is a rendered consumer of the hidden target"
    );
    assert!(!bool_expr(&env, "LineControl:IsRectValid()"));
    let buckets = {
        let mut state = env.state().borrow_mut();
        let _ = state.get_strata_buckets();
        state.strata_buckets.as_ref().unwrap().clone()
    };
    let batch = {
        let state = env.state().borrow();
        build_quad_batch_for_registry(
            RegistryQuadBatchParams::new(&state.widgets, (1024.0, 768.0), &buckets)
                .root_name(Some("VisibleTargetLine")),
        )
    };
    let line_vertices = &batch.vertices[batch.vertices.len().saturating_sub(4)..];
    assert_eq!(line_vertices.len(), 4, "last quad is the line");
    let min_x = line_vertices
        .iter()
        .map(|v| v.position[0])
        .fold(f32::INFINITY, f32::min);
    let max_x = line_vertices
        .iter()
        .map(|v| v.position[0])
        .fold(f32::NEG_INFINITY, f32::max);
    assert!(
        (min_x - 250.0 * UI_SCALE).abs() < 0.01,
        "line start must follow resized hidden target: min_x={min_x}"
    );
    assert!(
        (max_x - 300.0 * UI_SCALE).abs() < 0.01,
        "line end stays on fixed target: max_x={max_x}"
    );
}

#[cfg(feature = "gui")]
#[test]
fn hovered_button_highlight_resolves_hidden_dirty_texture_before_render() {
    use wow_ui_sim::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
    use wow_ui_sim::render::texture::UI_SCALE;

    let env = frame_env(
        r#"
        local button = CreateFrame('Button', 'HoverProbeButton', UIParent)
        button:SetSize(100, 40)
        button:SetPoint('CENTER')
        button:SetHighlightTexture('Interface\\Buttons\\ButtonHilight-Square')
        local highlight = button:GetHighlightTexture()
        highlight:ClearAllPoints()
        highlight:SetPoint('CENTER')
        highlight:SetSize(40, 20)
        local control = CreateFrame('Frame', 'HoverProbeControl', UIParent)
        control:SetSize(100, 40)
        control:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 20, -20)
        HoverProbeHighlight = highlight
        "#,
    );
    settle_layout(&env);
    env.exec(
        r#"
        HoverProbeButton:GetHighlightTexture():SetWidth(80)
        HoverProbeControl:Hide()
        HoverProbeControl:SetWidth(120)
        ImmediateHighlight = HoverProbeButton:GetHighlightTexture():IsRectValid()
        "#,
    )
    .unwrap();
    assert!(!bool_expr(&env, "ImmediateHighlight"));
    env.fire_on_update(0.016).unwrap();
    assert!(
        bool_expr(&env, "HoverProbeButton:GetHighlightTexture():IsRectValid()"),
        "visible button hover renders its hidden highlight slot"
    );
    assert!(!bool_expr(&env, "HoverProbeControl:IsRectValid()"));
    let button_id = {
        env.state()
            .borrow()
            .widgets
            .get_id_by_name("HoverProbeButton")
            .unwrap()
    };
    let buckets = {
        let mut state = env.state().borrow_mut();
        let _ = state.get_strata_buckets();
        state.strata_buckets.as_ref().unwrap().clone()
    };
    let batch = {
        let state = env.state().borrow();
        build_quad_batch_for_registry(
            RegistryQuadBatchParams::new(&state.widgets, (1024.0, 768.0), &buckets)
                .root_name(Some("HoverProbeButton"))
                .hovered_frame(Some(button_id)),
        )
    };
    let highlight_vertices = &batch.vertices[batch.vertices.len().saturating_sub(4)..];
    assert_eq!(
        highlight_vertices.len(),
        4,
        "last quad is the hover highlight"
    );
    let min_x = highlight_vertices
        .iter()
        .map(|v| v.position[0])
        .fold(f32::INFINITY, f32::min);
    let max_x = highlight_vertices
        .iter()
        .map(|v| v.position[0])
        .fold(f32::NEG_INFINITY, f32::max);
    assert!(
        ((max_x - min_x) - 80.0 * UI_SCALE).abs() < 0.01,
        "hover highlight must use resized hidden texture width: {min_x}..{max_x}"
    );
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn resize_to_bounds_rect_resolves_hidden_dirty_child_synchronously() {
    let env = frame_env(
        r#"
        local box = CreateFrame('Frame', 'ResizeBoundsBox', UIParent)
        box:SetSize(100, 100)
        box:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 10, -10)
        local child = CreateFrame('Frame', 'ResizeBoundsChild', box)
        child:SetSize(40, 20)
        child:SetPoint('TOPLEFT', box, 'TOPLEFT', 0, 0)
        "#,
    );
    settle_layout(&env);
    env.exec(
        r#"
        ResizeBoundsBox:Hide()
        ResizeBoundsChild:SetWidth(80)
        ResizeBoundsBox:ResizeToBoundsRect()
        ResizeImmediateWidth = ResizeBoundsBox:GetWidth()
        ResizeImmediateHeight = ResizeBoundsBox:GetHeight()
        ResizeChildValid = ResizeBoundsChild:IsRectValid()
        ResizeBoundsBox:Show()
        "#,
    )
    .unwrap();
    let width: f64 = env.eval("return ResizeImmediateWidth").unwrap();
    let height: f64 = env.eval("return ResizeImmediateHeight").unwrap();
    assert!(
        (width - 80.0).abs() < 0.01 && (height - 20.0).abs() < 0.01,
        "ResizeToBoundsRect must see hidden dirty child size: {width}x{height}"
    );
    assert!(bool_expr(&env, "ResizeChildValid"));
}

#[test]
fn hidden_chain_heartbeat_keeps_all_dirty_roots_deferred() {
    let mut setup = String::from(
        r#"
        HiddenChain = {}
        local previous = CreateFrame('Frame', 'HiddenChainRoot', UIParent)
        previous:SetSize(100, 20)
        previous:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 10, -10)
        "#,
    );
    for index in 1..=24 {
        setup.push_str(&format!(
            r#"
            local frame{index} = CreateFrame('Frame', 'HiddenChainFrame{index}', UIParent)
            frame{index}:SetSize(100, 20)
            frame{index}:SetPoint('LEFT', previous, 'RIGHT', 0, 0)
            HiddenChain[{index}] = frame{index}
            previous = frame{index}
            "#,
        ));
    }
    let env = frame_env(&setup);
    settle_layout(&env);
    let mut script = String::from("HiddenChainRoot:Hide()\n");
    for index in 1..=24 {
        script.push_str(&format!(
            "HiddenChain[{index}]:Hide()\nHiddenChain[{index}]:SetWidth({})\n",
            110 + index
        ));
    }
    script.push_str("HiddenChainRoot:SetWidth(120)\n");
    env.exec(&script).unwrap();
    env.fire_on_update(0.016).unwrap();
    for index in 1..=24 {
        let name = format!("HiddenChainFrame{index}");
        assert!(
            !cached_rect(&env, &name).1,
            "hidden chained root {name} must stay invalid"
        );
    }
    assert!(!cached_rect(&env, "HiddenChainRoot").1);
}

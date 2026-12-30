//! Heartbeat layout resolution for frames that differ only in visibility.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

#[cfg(feature = "gui")]
use sim_gui::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
use wow_ui_sim::lua_api::WowLuaEnv;
#[cfg(feature = "gui")]
use wow_ui_sim::render::texture::UI_SCALE;

const SCALE_HIDDEN_FIXTURE: &str = r#"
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
"#;

const SCALE_HIDDEN_TRIGGER: &str = r#"
    ScaleHiddenParent:Hide()
    ScaleControl:Hide()
    ScaleHiddenParent:SetScale(2)
    ScaleControl:SetWidth(120)
    ImmediateHidden = ScaleHiddenParent:IsRectValid()
"#;

const LINE_ENDPOINT_FIXTURE: &str = r#"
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
"#;

const LINE_ENDPOINT_TRIGGER: &str = r#"
    LineHiddenTarget:Hide()
    LineControl:Hide()
    LineHiddenTarget:SetWidth(200)
    LineControl:SetWidth(120)
    ImmediateLineTarget = LineHiddenTarget:IsRectValid()
"#;

const BUTTON_HIGHLIGHT_FIXTURE: &str = r#"
    local button = CreateFrame('Button', 'HighlightProbeButton', UIParent)
    button:SetSize(100, 40)
    button:SetPoint('CENTER')
    button:SetHighlightTexture('Interface\\Buttons\\ButtonHilight-Square')
    local highlight = button:GetHighlightTexture()
    highlight:ClearAllPoints()
    highlight:SetPoint('CENTER')
    highlight:SetSize(40, 20)
    highlight:Hide()
    local control = CreateFrame('Frame', 'HighlightProbeControl', UIParent)
    control:SetSize(100, 40)
    control:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 20, -20)
    HighlightProbeTexture = highlight
"#;

const BUTTON_HIGHLIGHT_TRIGGER: &str = r#"
    HighlightProbeTexture:SetWidth(80)
    HighlightProbeControl:SetWidth(120)
"#;

const RESIZE_BOUNDS_FIXTURE: &str = r#"
    local box = CreateFrame('Frame', 'ResizeBoundsBox', UIParent)
    box:SetSize(100, 100)
    box:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 10, -10)
    local child = CreateFrame('Frame', 'ResizeBoundsChild', box)
    child:SetSize(40, 20)
    child:SetPoint('TOPLEFT', box, 'TOPLEFT', 0, 0)
"#;

const RESIZE_BOUNDS_TRIGGER: &str = r#"
    ResizeBoundsBox:Hide()
    ResizeBoundsChild:SetWidth(80)
    ResizeBoundsBox:ResizeToBoundsRect()
    ResizeImmediateWidth = ResizeBoundsBox:GetWidth()
    ResizeImmediateHeight = ResizeBoundsBox:GetHeight()
    ResizeBoundsBox:Show()
"#;

// The hidden parent hides the new slot without changing its shown flag.
const REPLACE_HIGHLIGHT_FIXTURE: &str = r#"
    local holder = CreateFrame('Frame', 'ReplaceProbeHolder', UIParent)
    holder:SetAllPoints()
    holder:Hide()
    local button = CreateFrame('Button', 'ReplaceProbeButton', holder)
    button:SetSize(100, 40)
    button:SetPoint('CENTER')
    button:SetHighlightTexture('Interface\\Buttons\\ButtonHilight-Square')
    ReplaceProbeOld = button:GetHighlightTexture()
    ReplaceProbeOld:Hide()
    local second = button:CreateTexture('ReplaceProbeHighlightB')
    second:SetTexture('Interface\\Buttons\\ButtonHilight-Square')
    second:ClearAllPoints()
    second:SetPoint('CENTER')
    second:SetSize(40, 20)
"#;

const REPLACE_HIGHLIGHT_TRIGGER: &str = r#"
    ReplaceProbeButton:SetHighlightTexture(ReplaceProbeHighlightB)
    ReplaceProbeOld:SetWidth(120)
"#;

fn bool_expr(env: &WowLuaEnv, expr: &str) -> bool {
    env.eval::<bool>(&format!("return {expr}")).unwrap()
}

fn frame_env(setup: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(1024.0, 768.0);
    env.exec(setup).unwrap();
    env
}

fn frame_id_by_name(env: &WowLuaEnv, name: &str) -> u64 {
    env.state().borrow().widgets.get_id_by_name(name).unwrap()
}

fn cached_rect(env: &WowLuaEnv, name: &str) -> (wow_ui_sim::LayoutRect, bool) {
    cached_rect_by_id(env, frame_id_by_name(env, name))
}

fn cached_rect_by_id(env: &WowLuaEnv, id: u64) -> (wow_ui_sim::LayoutRect, bool) {
    let state = env.state().borrow();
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

#[cfg(feature = "gui")]
fn current_strata_buckets(env: &WowLuaEnv) -> Vec<Vec<u64>> {
    let mut state = env.state().borrow_mut();
    let _ = state.get_strata_buckets();
    state.strata_buckets.as_ref().unwrap().clone()
}

#[cfg(feature = "gui")]
fn last_quad_bounds(env: &WowLuaEnv, root: &str) -> (f32, f32) {
    let buckets = current_strata_buckets(env);
    let batch = {
        let state = env.state().borrow();
        let params = RegistryQuadBatchParams::new(&state.widgets, (1024.0, 768.0), &buckets)
            .root_name(Some(root));
        build_quad_batch_for_registry(params)
    };
    let vertices = &batch.vertices[batch.vertices.len().saturating_sub(4)..];
    assert_eq!(vertices.len(), 4, "last quad is the rendered target");
    let min_x = vertices
        .iter()
        .map(|v| v.position[0])
        .fold(f32::INFINITY, f32::min);
    let max_x = vertices
        .iter()
        .map(|v| v.position[0])
        .fold(f32::NEG_INFINITY, f32::max);
    (min_x, max_x)
}

fn hidden_chain_setup(depth: usize) -> String {
    let mut setup = String::from(
        r#"
        HiddenChain = {}
        local previous = CreateFrame('Frame', 'HiddenChainRoot', UIParent)
        previous:SetSize(100, 20)
        previous:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 10, -10)
        "#,
    );
    for index in 1..=depth {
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
    setup
}

fn hidden_chain_dirty_script(depth: usize) -> String {
    let mut script = String::from("HiddenChainRoot:Hide()\n");
    for index in 1..=depth {
        script.push_str(&format!(
            "HiddenChain[{index}]:Hide()\nHiddenChain[{index}]:SetWidth({})\n",
            110 + index
        ));
    }
    script.push_str("HiddenChainRoot:SetWidth(120)\n");
    script
}

fn assert_hidden_chain_invalid(env: &WowLuaEnv, depth: usize) {
    for index in 1..=depth {
        let name = format!("HiddenChainFrame{index}");
        assert!(
            !cached_rect(env, &name).1,
            "hidden chained root {name} must stay invalid"
        );
    }
    assert!(!cached_rect(env, "HiddenChainRoot").1);
}

const NESTED_TRIGGER_DRIVER: &str = r#"
    local control = CreateFrame('Frame', 'NestedTriggerControl', UIParent)
    control:SetSize(100, 40)
    control:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 20, -20)
    assert(control:GetRect())
    local driver = CreateFrame('Frame', 'NestedTriggerDriver', UIParent)
    driver:SetSize(10, 10)
    driver:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 0, 0)
    NestedTriggerTick = 0
    driver:SetScript('OnUpdate', function()
        NestedTriggerTick = NestedTriggerTick + 1
        NestedTriggerParent:SetWidth(100 + (NestedTriggerTick % 2))
        NestedTriggerControl:SetWidth(100 + (NestedTriggerTick % 2))
    end)
"#;

fn nested_trigger_fixture(depth: usize) -> String {
    let mut setup = String::from(
        r#"
        local previous = CreateFrame('Frame', 'NestedTriggerParent', UIParent)
        previous:SetSize(100, 100)
        previous:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 10, -10)
        "#,
    );
    for index in 1..=depth {
        setup.push_str(&format!(
            r#"
            local frame{index} = CreateFrame('Frame', 'NestedTriggerFrame{index}', previous)
            frame{index}:SetSize(100, 20)
            frame{index}:Show()
            frame{index}:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 0, 0)
            previous = frame{index}
            "#,
        ));
    }
    setup.push_str(NESTED_TRIGGER_DRIVER);
    setup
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

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const HIDDEN_ANCHOR_WITH_TWO_DEPENDENTS: &str = r#"
    local anchor = CreateFrame('Frame', 'DemandAnchor', UIParent)
    anchor:SetSize(100, 40)
    anchor:SetPoint('LEFT', UIParent, 'LEFT', 20, 0)
    anchor:Hide()
    for _, name in ipairs({'DemandVisible', 'DemandHidden'}) do
        local frame = CreateFrame('Frame', name, UIParent)
        frame:SetSize(20, 20)
        frame:SetPoint('LEFT', anchor, 'RIGHT', 0, 0)
    end
    DemandHidden:Hide()
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn heartbeat_resolves_hidden_anchor_without_resolving_hidden_sibling() {
    let env = frame_env(HIDDEN_ANCHOR_WITH_TWO_DEPENDENTS);
    settle_layout(&env);
    let (before, valid) = cached_rect(&env, "DemandVisible");
    assert!(valid);
    assert!(bool_expr(&env, "DemandHidden:IsRectValid()"));
    env.exec("DemandHidden:SetWidth(30); DemandAnchor:SetWidth(200)")
        .unwrap();
    assert!(bool_expr(
        &env,
        "not DemandAnchor:IsRectValid() and not DemandHidden:IsRectValid()"
    ));
    env.fire_on_update(0.016).unwrap();
    assert!(bool_expr(
        &env,
        "not DemandAnchor:IsVisible() and DemandAnchor:IsRectValid()"
    ));
    let (after, valid) = cached_rect(&env, "DemandVisible");
    assert!(valid);
    assert_eq!(after.x - before.x, 100.0);
    assert!(
        !bool_expr(&env, "DemandHidden:IsRectValid()"),
        "an independently dirty hidden sibling must not resolve"
    );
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

#[cfg(feature = "client-retail")]
fn assert_hidden_dependent_resolves_on_show(additional_anchor: &str, resize: &str) {
    let env = frame_env(
        r#"
        local anchor = CreateFrame('Frame', 'StableAnchor', UIParent)
        anchor:SetSize(100, 40)
        anchor:SetPoint('LEFT', UIParent, 'LEFT', 20, 0)
        local dependent = CreateFrame('Frame', 'StableDependent', UIParent)
        dependent:SetSize(20, 20)
        dependent:SetPoint('LEFT', anchor, 'RIGHT')
        dependent:Hide()
        "#,
    );
    env.exec(additional_anchor).unwrap();
    settle_layout(&env);
    assert!(bool_expr(&env, "StableDependent:IsRectValid()"));
    let (before, _) = cached_rect(&env, "StableAnchor");
    env.exec(resize).unwrap();
    assert!(!bool_expr(&env, "StableDependent:IsRectValid()"));
    env.fire_on_update(0.016).unwrap();
    assert_eq!(cached_rect(&env, "StableAnchor"), (before, true));
    assert!(!bool_expr(&env, "StableDependent:IsRectValid()"));
    env.exec("StableDependent:Show()").unwrap();
    env.fire_on_update(0.016).unwrap();
    assert!(
        bool_expr(&env, "StableDependent:IsRectValid()"),
        "shown dependent must resolve without a geometry query"
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn showing_hidden_dependent_after_net_zero_anchor_resize_resolves_rect() {
    assert_hidden_dependent_resolves_on_show(
        "",
        "StableAnchor:SetWidth(200); StableAnchor:SetWidth(100)",
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn showing_hidden_dependent_after_two_point_anchor_resize_resolves_rect() {
    assert_hidden_dependent_resolves_on_show(
        "StableAnchor:SetPoint('RIGHT', UIParent, 'LEFT', 120, 0)",
        "StableAnchor:SetWidth(200)",
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const STORED_HIDDEN_ANCHOR_FIXTURE: &str = r#"
    local parent = CreateFrame('Frame', 'StableParent', UIParent)
    parent:SetSize(100, 40)
    parent:SetPoint('LEFT', UIParent, 'LEFT', 20, 0)
    local child = CreateFrame('Frame', 'StableChild', parent)
    child:SetSize(20, 20)
    child:SetPoint('LEFT', parent, 'RIGHT')
    child:Hide()
    local sibling = CreateFrame('Frame', 'StableSibling', UIParent)
    sibling:SetSize(10, 10)
    sibling:SetPoint('LEFT', child, 'RIGHT')
    sibling:Hide()
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn showing_dependent_of_stored_hidden_child_after_net_zero_resize() {
    let env = frame_env(STORED_HIDDEN_ANCHOR_FIXTURE);
    settle_layout(&env);
    let (child_rect, child_valid) = cached_rect(&env, "StableChild");
    let (sibling_rect, sibling_valid) = cached_rect(&env, "StableSibling");
    assert!(child_valid && sibling_valid);
    env.exec("StableParent:SetWidth(200); StableParent:SetWidth(100)")
        .unwrap();
    assert!(!bool_expr(&env, "StableChild:IsRectValid()"));
    assert!(!bool_expr(&env, "StableSibling:IsRectValid()"));
    env.fire_on_update(0.016).unwrap();
    assert_eq!(cached_rect(&env, "StableChild"), (child_rect, true));
    assert!(
        !bool_expr(&env, "StableSibling:IsRectValid()"),
        "the first heartbeat must not resolve the hidden dependent"
    );
    env.exec("StableSibling:Show()").unwrap();
    env.fire_on_update(0.016).unwrap();
    assert!(
        bool_expr(&env, "StableSibling:IsRectValid()"),
        "shown dependent of a stored hidden child must resolve without a geometry query"
    );
    assert_eq!(cached_rect(&env, "StableSibling").0, sibling_rect);
}

#[test]
fn showing_hidden_child_exposes_current_rect_after_parent_scale() {
    let env = frame_env(
        r#"
        local parent = CreateFrame('Frame', 'RevealScaleParent', UIParent)
        parent:SetSize(100, 40)
        parent:SetPoint('LEFT')
        local child = CreateFrame('Frame', 'RevealScaleChild', parent)
        child:SetSize(40, 20)
        child:SetPoint('LEFT', UIParent, 'LEFT', 50, 0)
        child:Hide()
        "#,
    );
    settle_layout(&env);
    let (before, valid) = cached_rect(&env, "RevealScaleChild");
    assert!(valid);
    env.exec("RevealScaleParent:SetScale(2)").unwrap();
    assert!(!bool_expr(&env, "RevealScaleChild:IsRectValid()"));
    env.fire_on_update(0.016).unwrap();
    env.exec("RevealScaleChild:Show()").unwrap();
    env.fire_on_update(0.016).unwrap();
    let (after, valid) = cached_rect(&env, "RevealScaleChild");
    assert!(valid);
    assert_eq!(after.width, before.width * 2.0);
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
        local _, _, width = f:GetRect()
        ProbeWidth = width
        ProbeAfterGetter = not f:IsVisible() and f:IsRectValid()
        "#,
    );
    assert_immediate_invalid(&env, "hidden getter");
    assert!(bool_expr(&env, "ProbeAfterGetter"));
    assert_eq!(env.eval::<f64>("return ProbeWidth").unwrap(), 200.0);
}

#[test]
fn visible_dependent_of_hidden_child_scale_updates_cached_rect() {
    let env = frame_env(SCALE_HIDDEN_FIXTURE);
    settle_layout(&env);
    let (initial, valid) = cached_rect(&env, "ScaleVisibleSibling");
    assert!(valid);
    assert!((initial.x - 150.0).abs() < 0.01, "initial x={}", initial.x);
    env.exec(SCALE_HIDDEN_TRIGGER).unwrap();
    assert!(!bool_expr(&env, "ImmediateHidden"));
    env.fire_on_update(0.016).unwrap();
    env.fire_on_update(0.016).unwrap();
    let (after, after_valid) = cached_rect(&env, "ScaleVisibleSibling");
    assert!(after_valid, "visible dependent must resolve by heartbeat");
    assert!(
        (after.x - 300.0).abs() < 0.01,
        "visible dependent must track scaled hidden child: x={}",
        after.x
    );
    assert!(!bool_expr(&env, "ScaleControl:IsRectValid()"));
}

#[cfg(feature = "gui")]
#[test]
fn visible_line_endpoints_resolve_hidden_dirty_target_before_render() {
    let env = frame_env(LINE_ENDPOINT_FIXTURE);
    settle_layout(&env);
    env.exec(LINE_ENDPOINT_TRIGGER).unwrap();
    assert!(!bool_expr(&env, "ImmediateLineTarget"));
    env.fire_on_update(0.016).unwrap();
    assert!(
        bool_expr(&env, "LineHiddenTarget:IsRectValid()"),
        "visible line endpoint is a rendered consumer of the hidden target"
    );
    assert!(!bool_expr(&env, "LineControl:IsRectValid()"));
    let (min_x, max_x) = last_quad_bounds(&env, "VisibleTargetLine");
    assert!(
        (min_x - 250.0 * UI_SCALE).abs() < 0.01,
        "line start must follow resized hidden target: min_x={min_x}"
    );
    assert!(
        (max_x - 300.0 * UI_SCALE).abs() < 0.01,
        "line end stays on fixed target: max_x={max_x}"
    );
}

fn deferred_button_highlight() -> WowLuaEnv {
    let env = frame_env(BUTTON_HIGHLIGHT_FIXTURE);
    settle_layout(&env);
    assert!(bool_expr(&env, "HighlightProbeTexture:IsRectValid()"));
    assert!(bool_expr(
        &env,
        "HighlightProbeButton:IsVisible() and not HighlightProbeTexture:IsVisible()"
    ));
    env.exec(BUTTON_HIGHLIGHT_TRIGGER).unwrap();
    assert!(!bool_expr(&env, "HighlightProbeTexture:IsRectValid()"));
    assert!(!bool_expr(&env, "HighlightProbeControl:IsRectValid()"));
    env.fire_on_update(0.016).unwrap();
    assert!(bool_expr(&env, "HighlightProbeControl:IsRectValid()"));
    assert!(
        !bool_expr(&env, "HighlightProbeTexture:IsRectValid()"),
        "visible button does not resolve its hidden highlight on heartbeat"
    );
    env
}

#[test]
fn hidden_button_highlight_resolves_after_show() {
    let env = deferred_button_highlight();
    env.exec("HighlightProbeTexture:Show()").unwrap();
    env.fire_on_update(0.016).unwrap();
    assert!(bool_expr(&env, "HighlightProbeTexture:IsRectValid()"));
}

#[test]
fn hidden_button_highlight_resolves_on_direct_query() {
    let env = deferred_button_highlight();
    let (_, _, width, _): (f64, f64, f64, f64) =
        env.eval("return HighlightProbeTexture:GetRect()").unwrap();
    assert_eq!(width, 80.0);
    assert!(bool_expr(
        &env,
        "not HighlightProbeTexture:IsVisible() and HighlightProbeTexture:IsRectValid()"
    ));
}

fn assert_replaced_highlight_slots(env: &WowLuaEnv, new_id: u64, old_id: u64) {
    let (new_rect, new_valid) = cached_rect_by_id(env, new_id);
    let (_old_rect, old_valid) = cached_rect_by_id(env, old_id);
    assert!(
        new_valid,
        "shown highlight slot must resolve after its parent shows"
    );
    assert!(
        (new_rect.width - 80.0).abs() < 0.01,
        "new highlight keeps its resized width: {}",
        new_rect.width
    );
    assert!(
        !old_valid,
        "replaced highlight must not validate through its stale parent_key"
    );
}

#[test]
fn button_highlight_replacement_keeps_hidden_slots_invalid_until_visible() {
    let env = frame_env(REPLACE_HIGHLIGHT_FIXTURE);
    settle_layout(&env);
    let button_id = frame_id_by_name(&env, "ReplaceProbeButton");
    let old_id = {
        let state = env.state().borrow();
        state.widgets.get(button_id).unwrap().children_keys["HighlightTexture"]
    };
    let new_id = frame_id_by_name(&env, "ReplaceProbeHighlightB");
    env.exec("ReplaceProbeHighlightB:SetWidth(80)").unwrap();
    env.fire_on_update(0.016).unwrap();
    assert!(
        !cached_rect_by_id(&env, new_id).1,
        "hidden new highlight must stay deferred before the slot swap"
    );
    env.exec(REPLACE_HIGHLIGHT_TRIGGER).unwrap();
    env.fire_on_update(0.016).unwrap();
    assert!(!cached_rect_by_id(&env, new_id).1);
    assert!(!cached_rect_by_id(&env, old_id).1);
    env.exec("ReplaceProbeHolder:Show()").unwrap();
    env.fire_on_update(0.016).unwrap();
    assert_replaced_highlight_slots(&env, new_id, old_id);
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn resize_to_bounds_rect_resolves_hidden_dirty_child_synchronously() {
    let env = frame_env(RESIZE_BOUNDS_FIXTURE);
    settle_layout(&env);
    env.exec(RESIZE_BOUNDS_TRIGGER).unwrap();
    let width: f64 = env.eval("return ResizeImmediateWidth").unwrap();
    let height: f64 = env.eval("return ResizeImmediateHeight").unwrap();
    assert!(
        (width - 80.0).abs() < 0.01 && (height - 20.0).abs() < 0.01,
        "ResizeToBoundsRect must see hidden dirty child size: {width}x{height}"
    );
}

#[test]
fn hidden_chain_heartbeat_keeps_all_dirty_roots_deferred() {
    const DEPTH: usize = 24;
    let env = frame_env(&hidden_chain_setup(DEPTH));
    settle_layout(&env);
    env.exec(&hidden_chain_dirty_script(DEPTH)).unwrap();
    env.fire_on_update(0.016).unwrap();
    assert_hidden_chain_invalid(&env, DEPTH);
}

#[test]
fn hidden_parent_resize_keeps_a_nested_chain_on_uiparent_valid() {
    const DEPTH: usize = 24;
    let env = frame_env(&nested_trigger_fixture(DEPTH));
    settle_layout(&env);
    env.exec("NestedTriggerParent:Hide()").unwrap();
    for tick in 1..=4 {
        env.fire_on_update(0.016).unwrap();
        assert!(!bool_expr(&env, "NestedTriggerParent:IsRectValid()"));
        for index in 1..=DEPTH {
            let name = format!("NestedTriggerFrame{index}");
            assert!(cached_rect(&env, &name).1, "{name} in tick {tick}");
        }
    }
    assert!(
        bool_expr(&env, "NestedTriggerControl:IsRectValid()"),
        "visible control must resolve on the same tick"
    );
}

/// `BehindTarget` is hidden. `BehindDependent` hangs on it and is a child of the
/// visible `BehindParent`, so a layout of the parent reaches it first.
const BEHIND_DEFERRED_FIXTURE: &str = r#"
    BehindTarget = CreateFrame('Frame', nil, UIParent)
    BehindTarget:SetSize(100, 40)
    BehindTarget:SetPoint('LEFT', UIParent, 'LEFT', 20, 0)
    BehindTarget:Hide()
    BehindParent = CreateFrame('Frame', nil, UIParent)
    BehindParent:SetSize(200, 200)
    BehindParent:SetPoint('CENTER')
    BehindDependent = CreateFrame('Frame', nil, BehindParent)
    BehindDependent:SetSize(20, 20)
    BehindDependent:SetPoint('LEFT', BehindTarget, 'RIGHT')
"#;

#[test]
fn visible_dependent_of_hidden_target_is_invalid_after_each_change() {
    let env = frame_env(BEHIND_DEFERRED_FIXTURE);
    settle_layout(&env);
    for width in [150, 200] {
        env.exec(&format!("BehindTarget:SetWidth({width})"))
            .unwrap();
        assert!(!bool_expr(&env, "BehindDependent:IsRectValid()"));
        env.fire_on_update(0.016).unwrap();
        assert!(bool_expr(
            &env,
            "BehindTarget:IsRectValid() and BehindDependent:IsRectValid()"
        ));
    }
}

#[test]
fn hidden_dependent_waits_for_its_hidden_target_when_its_parent_resolves() {
    let env = frame_env(BEHIND_DEFERRED_FIXTURE);
    env.exec("BehindDependent:Hide()").unwrap();
    settle_layout(&env);
    env.exec("BehindTarget:SetWidth(150); BehindParent:SetWidth(300)")
        .unwrap();
    env.fire_on_update(0.016).unwrap();
    assert!(bool_expr(&env, "BehindParent:IsRectValid()"));
    assert_behind_target_waits_and_follows(&env);
}

#[test]
fn new_hidden_dependent_waits_for_its_hidden_target() {
    let env = frame_env(BEHIND_DEFERRED_FIXTURE);
    settle_layout(&env);
    env.exec(
        r#"
        BehindTarget:SetWidth(150)
        BehindDependent = CreateFrame('Frame', nil, BehindParent)
        BehindDependent:Hide()
        BehindDependent:SetSize(20, 20)
        BehindDependent:SetPoint('LEFT', BehindTarget, 'RIGHT')
        "#,
    )
    .unwrap();
    // The first fixture dependent is visible and would resolve the target.
    env.exec("select(1, BehindParent:GetChildren()):Hide()")
        .unwrap();
    env.fire_on_update(0.016).unwrap();
    assert_behind_target_waits_and_follows(&env);
}

fn assert_behind_target_waits_and_follows(env: &WowLuaEnv) {
    let both_wait = "not BehindTarget:IsRectValid() and not BehindDependent:IsRectValid()";
    assert!(bool_expr(env, both_wait), "after the first change");
    env.exec("BehindTarget:SetWidth(200)").unwrap();
    assert!(bool_expr(env, both_wait), "after the second change");
    env.exec("BehindDependent:Show()").unwrap();
    env.fire_on_update(0.016).unwrap();
    assert!(bool_expr(env, "BehindDependent:IsRectValid()"));
    let left: f64 = env.eval("return (BehindDependent:GetLeft())").unwrap();
    assert!((left - 220.0).abs() < 0.01, "left={left}");
}

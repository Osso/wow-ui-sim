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
    env.exec(setup).unwrap();
    env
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

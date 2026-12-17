//! Observable client contracts exercised by the upstream Wowless addons.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn retail_reverse_walk() -> bool {
    wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Retail
}

#[test]
fn resize_invalidates_hidden_anchor_and_transitive_dependents() {
    let env = WowLuaEnv::new().unwrap();
    let modern = wow_ui_sim::client_profile::ACTIVE.uses_wowless_pass_geometry();
    let retail = retail_reverse_walk();
    env.exec(&format!(
        r#"
        local p = CreateFrame('Frame')
        p:SetSize(100, 100)
        p:SetPoint('CENTER')
        p:Hide()
        local f = CreateFrame('Frame')
        f:SetSize(50, 50)
        f:SetPoint('CENTER', p)
        local child = CreateFrame('Frame', nil, f)
        child:SetAllPoints(f)
        assert(p:GetRect() and f:GetRect() and child:GetRect())
        p:SetWidth(100)
        assert(p:IsRectValid() and f:IsRectValid() and child:IsRectValid())
        p:SetWidth(200)
        if {modern} then assert(not p:IsRectValid()) end
        if {retail} then assert(not f:IsRectValid() and not child:IsRectValid()) end
        assert(p:GetWidth() == 200 and p:IsRectValid())
        if {retail} then assert(not f:IsRectValid() and not child:IsRectValid()) end
        assert(child:GetRect())
        assert(not p:IsVisible() and p:IsRectValid() and f:IsRectValid() and child:IsRectValid())
    "#
    ))
    .unwrap();
}

#[test]
fn clean_geometry_query_allows_an_existing_shared_view() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local f=CreateFrame('Frame', 'CachedProbe', nil)
        f:SetPoint('CENTER')
        f:SetSize(100,20)
        assert(f:GetWidth()==100)
    "#,
    )
    .unwrap();
    let view = env.state().borrow();
    assert_eq!(
        env.eval::<f64>("return CachedProbe:GetWidth()").unwrap(),
        100.0
    );
    drop(view);
}

fn bounds_and_hit_probe_script(modern: bool, retail: bool) -> String {
    format!(
        r#"
        local function sibling() return CreateFrame('Frame', nil, UIParent) end
        local probe = sibling()
        probe:SetSize(10,10)
        probe:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 150,0)
        assert(probe:GetWidth() == 10)
        for _, query in ipairs({{'GetBoundsRect','IsMouseOver','Intersects'}}) do
            local a,b,c = sibling(),sibling(),sibling()
            a:SetPoint('TOPLEFT', UIParent, 'TOPLEFT')
            a:SetSize(100,20)
            b:SetAllPoints(a)
            c:SetAllPoints(b)
            c:EnableMouse(true)
            assert(c:GetWidth() == 100)
            a:SetWidth(200)
            if {retail} then assert(not c:IsRectValid()) end
            assert(a:GetWidth() == 200)
            if {modern} then
                if query == 'GetBoundsRect' then
                    assert(select(3,c:GetBoundsRect()) == 200)
                elseif query == 'IsMouseOver' then assert(c:IsMouseOver())
                else assert(c:Intersects(probe)) end
            end
        end
    "#
    )
}

#[test]
fn bounds_and_hit_queries_follow_transitive_anchor_changes() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().mouse_position = Some((150.0, 10.0));
    let modern = wow_ui_sim::client_profile::ACTIVE.uses_wowless_pass_geometry();
    let retail = retail_reverse_walk();
    env.exec(&bounds_and_hit_probe_script(modern, retail))
        .unwrap();
}

#[test]
fn clean_bounds_query_allows_an_existing_shared_view() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local f = CreateFrame('Frame', nil, UIParent)
        f:SetAllPoints(UIParent)
        assert(f:GetRect())
        CleanSharedBounds = f
    "#,
    )
    .unwrap();
    let view = env.state().borrow();
    let width = env
        .eval::<f64>("return (select(3, CleanSharedBounds:GetBoundsRect()))")
        .unwrap();
    drop(view);
    assert!(width > 0.0);
}

#[test]
fn dirty_sibling_keeps_clean_bounds_query_shared_view() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local a = CreateFrame('Frame', nil, UIParent)
        a:SetPoint('TOPLEFT', UIParent, 'TOPLEFT')
        a:SetSize(100, 20)
        local b = CreateFrame('Frame', nil, UIParent)
        b:SetAllPoints(a)
        local c = CreateFrame('Frame', nil, UIParent)
        c:SetAllPoints(b)
        assert(c:GetWidth() == 100)
        a:SetWidth(200)
        assert(a:GetWidth() == 200)
        DirtySiblingBounds = c
    "#,
    )
    .unwrap();
    let modern = wow_ui_sim::client_profile::ACTIVE.uses_wowless_pass_geometry();
    let view = env.state().borrow();
    let width = env
        .eval::<f64>("return (select(3, DirtySiblingBounds:GetBoundsRect()))")
        .unwrap();
    drop(view);
    if modern {
        assert_eq!(width, 200.0);
    }
}

#[test]
fn invisible_frames_resolve_on_explicit_geometry_query() {
    let env = WowLuaEnv::new().unwrap();
    let modern = wow_ui_sim::client_profile::ACTIVE.uses_wowless_pass_geometry();
    env.exec(&format!(
        r#"
        local parent = CreateFrame('Frame')
        parent:SetSize(100, 100)
        parent:SetPoint('CENTER')
        local child = CreateFrame('Frame', nil, parent)
        child:SetSize(50, 50)
        child:SetPoint('CENTER')
        assert(parent:GetRect() and child:GetRect())
        parent:Hide()
        parent:SetSize(200, 150)
        child:SetHeight(60)
        if {modern} then assert(not parent:IsRectValid() and not child:IsRectValid()) end
        assert(child:GetHeight() == 60)
        assert(child:IsRectValid() and parent:IsRectValid())
    "#
    ))
    .unwrap();
}

#[test]
fn scale_and_anchor_removal_invalidate_resolved_dependents() {
    let env = WowLuaEnv::new().unwrap();
    let modern = wow_ui_sim::client_profile::ACTIVE.uses_wowless_pass_geometry();
    let retail = retail_reverse_walk();
    env.exec(&format!(
        r#"
        local p = CreateFrame('Frame')
        p:SetSize(100, 100)
        p:SetPoint('CENTER')
        local f = CreateFrame('Frame')
        f:SetAllPoints(p)
        assert(f:GetRect() and p:IsRectValid() and f:IsRectValid())
        p:SetScale(1.5)
        if {modern} then assert(not p:IsRectValid()) end
        if {retail} then assert(not f:IsRectValid()) end
        assert(f:GetRect() and p:IsRectValid() and f:IsRectValid())
        p:ClearAllPoints()
        if {retail} then assert(not p:IsRectValid() and not f:IsRectValid()) end
        assert(not p:GetRect() and not f:GetRect())
    "#
    ))
    .unwrap();
}

#[test]
fn anchor_rebuild_preserves_remaining_edges_and_removes_replaced_targets() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        AnchorTarget = CreateFrame('Frame', nil, UIParent)
        AnchorTarget:SetSize(100, 100)
        AnchorTarget:SetPoint('CENTER')
        Anchored = CreateFrame('Frame', nil, UIParent)
        Anchored:SetSize(30, 30)
        Anchored:SetAllPoints(AnchorTarget)
    "#,
    )
    .unwrap();
    env.state().borrow_mut().widgets.rebuild_anchor_index();
    let retail = retail_reverse_walk();
    env.exec(&format!(
        r#"
        Anchored:SetPoint('TOPLEFT', UIParent, 'TOPLEFT')
        assert(Anchored:GetRect())
        AnchorTarget:SetWidth(120)
        if {retail} then assert(not Anchored:IsRectValid()) end
        Anchored:ClearAllPoints()
        Anchored:SetPoint('CENTER', UIParent)
        assert(AnchorTarget:GetRect() and Anchored:GetRect())
        AnchorTarget:SetWidth(140)
        assert(Anchored:IsRectValid())
    "#
    ))
    .unwrap();
}

#[test]
fn rejected_geometry_inputs_leave_cached_rect_valid() {
    let env = WowLuaEnv::new().unwrap();
    let modern_nan = wow_ui_sim::client_profile::ACTIVE.uses_wowless_pass_geometry();
    env.exec(&format!(
        r#"
        local f = CreateFrame('Frame')
        f:SetSize(100, 100)
        f:SetPoint('CENTER')
        assert(f:GetRect())
        if {modern_nan} then
            f:SetHeight(0/0)
            f:SetWidth(0/0)
            f:SetSize(0/0, 100)
            f:SetScale(0/0)
            f:SetScale(2^-23)
        end
        assert(f:GetWidth(true) == 100 and f:GetHeight(true) == 100)
        assert(f:GetScale() == 1 and f:IsRectValid())
    "#
    ))
    .unwrap();
}

#[test]
fn c_namespaces_are_plain_tables() {
    let env = WowLuaEnv::new().unwrap();
    let plain = wow_ui_sim::client_profile::ACTIVE.uses_wowless_pass_geometry();
    env.exec(&format!(
        r#"
        for _, name in ipairs({{'C_AddOns', 'C_Timer', 'C_UnitAuras', 'C_Container'}}) do
            local ns = _G[name]
            assert(type(ns) == 'table', name)
            if {plain} then
                assert(getmetatable(ns) == nil, name)
            end
            assert(ns.MissingMethod == nil and rawget(ns, 'MissingMethod') == nil)
        end
    "#
    ))
    .unwrap();
}

#[test]
fn duration_binding_methods_survive_assignment_attempts_and_ticks() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        Binding = C_DurationUtil.CreateDurationTextBinding()
        local other = C_DurationUtil.CreateDurationTextBinding()
        local method = Binding.IsEnabled
        local ok = pcall(function() Binding.IsEnabled = nil end)
        assert(Binding.IsEnabled == method and other.IsEnabled == method)
        Binding:Disable()
        assert(not Binding:IsEnabled() and other:IsEnabled())
        Binding.note = 'per-instance'
        assert(Binding.note == 'per-instance' and other.note == nil)
    "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec("Binding:Enable(); assert(Binding:IsEnabled())")
        .unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn frame_valid(env: &crate::lua_api::WowLuaEnv, name: &str) -> bool {
    let state = env.state();
    let sim = state.borrow();
    let id = sim.widgets.get_id_by_name(name).unwrap();
    sim.widgets.get(id).unwrap().rect_valid
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn hidden_work_setup(depth: usize) -> String {
    let mut setup = String::from(
        "HiddenWork = {}\nlocal previous = CreateFrame('Frame', 'HiddenWorkRoot', UIParent)\nprevious:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 10, -10)\n",
    );
    for index in 1..=depth {
        setup.push_str(&format!(
            "local f{index}=CreateFrame('Frame','HiddenWorkFrame{index}',UIParent)\nf{index}:SetSize(100,20)\nf{index}:SetPoint('LEFT',previous,'RIGHT',0,0)\nHiddenWork[{index}]=f{index}\nprevious=f{index}\n"
        ));
    }
    setup
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn hidden_work_dirty_script(depth: usize) -> String {
    let mut dirty = String::from("HiddenWorkRoot:Hide()\n");
    for index in 1..=depth {
        dirty.push_str(&format!(
            "HiddenWork[{index}]:Hide()\nHiddenWork[{index}]:SetWidth({})\n",
            110 + index
        ));
    }
    dirty.push_str("HiddenWorkRoot:SetWidth(120)\n");
    dirty
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn assert_hidden_work_invalid(env: &crate::lua_api::WowLuaEnv, depth: usize) {
    for index in 1..=depth {
        let name = format!("HiddenWorkFrame{index}");
        assert!(!frame_valid(env, &name), "{name} must stay invalid");
    }
    assert!(!frame_valid(env, "HiddenWorkRoot"));
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn assert_shared_relation_work(env: &crate::lua_api::WowLuaEnv, depth: usize) {
    env.state()
        .borrow()
        .widgets
        .heartbeat_relation_visits
        .set(0);
    env.fire_on_update(0.016).unwrap();
    let first = env.state().borrow().widgets.heartbeat_relation_visits.get();
    assert!(first > 0, "heartbeat must evaluate pending hidden roots");
    assert!(
        first <= 2 * (depth as u64 + 1),
        "shared reachability visits each root once, got {first}"
    );
    for _ in 0..8 {
        env.fire_on_update(0.016).unwrap();
    }
    assert_eq!(
        env.state().borrow().widgets.heartbeat_relation_visits.get(),
        first,
        "idle ticks must not re-walk deferred hidden roots"
    );
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn heartbeat_hidden_chain_relation_work_is_shared_and_idle_ticks_are_free() {
    const DEPTH: usize = 24;
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.set_screen_size(1024.0, 768.0);
    env.exec(&hidden_work_setup(DEPTH)).unwrap();
    env.state().borrow_mut().ensure_layout_rects();
    env.exec(&hidden_work_dirty_script(DEPTH)).unwrap();
    assert_shared_relation_work(&env, DEPTH);
    assert_hidden_work_invalid(&env, DEPTH);
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn nested_work_setup(depth: usize) -> String {
    let mut setup = String::from(
        "local previous=CreateFrame('Frame','NestedWorkParent',UIParent)\nprevious:SetSize(100,100)\nprevious:SetPoint('TOPLEFT',UIParent,'TOPLEFT',10,-10)\n",
    );
    for index in 1..=depth {
        setup.push_str(&format!(
            "local frame{index}=CreateFrame('Frame','NestedWorkFrame{index}',previous)\nframe{index}:SetSize(100,20)\nframe{index}:Show()\nframe{index}:SetPoint('TOPLEFT',UIParent,'TOPLEFT',0,0)\nprevious=frame{index}\n"
        ));
    }
    setup.push_str(
        "local control=CreateFrame('Frame','NestedWorkControl',UIParent)\ncontrol:SetSize(100,40)\ncontrol:SetPoint('TOPLEFT',UIParent,'TOPLEFT',20,-20)\nassert(control:GetRect())\nlocal driver=CreateFrame('Frame','NestedWorkDriver',UIParent)\ndriver:SetSize(10,10)\ndriver:SetPoint('TOPLEFT',UIParent,'TOPLEFT',0,0)\nNestedWorkTick=0\ndriver:SetScript('OnUpdate',function()\nNestedWorkTick=NestedWorkTick+1\nNestedWorkParent:SetWidth(100+(NestedWorkTick%2))\nNestedWorkControl:SetWidth(100+(NestedWorkTick%2))\nend)\n",
    );
    setup
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn nested_work_env(depth: usize) -> crate::lua_api::WowLuaEnv {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.set_screen_size(1024.0, 768.0);
    env.exec(&nested_work_setup(depth)).unwrap();
    env.state().borrow_mut().ensure_layout_rects();
    env.exec("NestedWorkParent:Hide()").unwrap();
    env
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn run_nested_work_tick(env: &crate::lua_api::WowLuaEnv) -> (u64, u64) {
    {
        let state = env.state();
        let sim = state.borrow();
        sim.widgets.heartbeat_relation_visits.set(0);
        sim.widgets.heartbeat_ancestry_visits.set(0);
    }
    env.fire_on_update(0.016).unwrap();
    let state = env.state();
    let sim = state.borrow();
    (
        sim.widgets.heartbeat_relation_visits.get(),
        sim.widgets.heartbeat_ancestry_visits.get(),
    )
}

/// A new size of the parent does not reach a frame that is anchored to UIParent
/// (answer 372 b).
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn assert_nested_work_state(env: &crate::lua_api::WowLuaEnv, depth: usize) {
    assert!(!frame_valid(env, "NestedWorkParent"));
    for index in 1..=depth {
        let name = format!("NestedWorkFrame{index}");
        assert!(frame_valid(env, &name), "{name} is anchored to UIParent");
    }
    assert!(frame_valid(env, "NestedWorkControl"));
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn nested_hidden_parent_resize_work_scales_linearly_with_depth() {
    const SHALLOW: usize = 16;
    const DEEP: usize = 32;
    let shallow = nested_work_env(SHALLOW);
    let deep = nested_work_env(DEEP);
    let (shallow_rel, shallow_anc) = run_nested_work_tick(&shallow);
    let (deep_rel, deep_anc) = run_nested_work_tick(&deep);
    assert!(shallow_rel > 0 && shallow_anc > 0);
    assert!(
        deep_rel <= 2 * shallow_rel,
        "relation visits must scale linearly: {shallow_rel} -> {deep_rel}"
    );
    assert!(
        deep_anc <= 2 * shallow_anc,
        "ancestry visits must scale linearly: {shallow_anc} -> {deep_anc}"
    );
    for _ in 0..3 {
        run_nested_work_tick(&shallow);
        run_nested_work_tick(&deep);
        assert_nested_work_state(&shallow, SHALLOW);
        assert_nested_work_state(&deep, DEEP);
    }
    let without_tick = nested_work_env(1);
    without_tick.exec("NestedWorkParent:SetWidth(150)").unwrap();
    assert_nested_work_state(&without_tick, 1);
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn line_field_common(count: usize) -> String {
    let mut setup = String::from(
        "local owner=CreateFrame('Frame','LineFieldOwner',UIParent)\nowner:SetSize(10,10)\nowner:SetPoint('TOPLEFT',UIParent,'TOPLEFT',-100,-100)\nowner:Hide()\nlocal hidden=CreateFrame('Frame','LineFieldHidden',UIParent)\nhidden:SetSize(100,20)\nhidden:SetPoint('LEFT',UIParent,'LEFT',50,-200)\nlocal fixed=CreateFrame('Frame','LineFieldFixed',UIParent)\nfixed:SetSize(20,20)\nfixed:SetPoint('LEFT',UIParent,'LEFT',400,-200)\nhidden:Hide()\n",
    );
    for _ in 0..count {
        setup.push_str("local line=owner:CreateLine(nil,'OVERLAY')\nline:SetStartPoint('LEFT',hidden,0,0)\nline:SetEndPoint('LEFT',fixed,0,0)\nline:SetThickness(1)\n");
    }
    setup.push_str("local driver=CreateFrame('Frame','LineFieldDriver',UIParent)\ndriver:SetSize(10,10)\ndriver:SetPoint('TOPLEFT',UIParent,'TOPLEFT',0,0)\nlocal peerA=CreateFrame('Frame','LineFieldPeerA',UIParent)\nlocal peerB=CreateFrame('Frame','LineFieldPeerB',UIParent)\npeerA:Hide()\npeerB:Hide()\nLineFieldTicks=0\n");
    setup
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn line_field_setup(count: usize) -> String {
    let mut setup = line_field_common(count);
    setup.push_str("driver:SetScript('OnUpdate',function(self)\nLineFieldTicks=LineFieldTicks+1\nself.peer=nil\nif LineFieldTicks%2==1 then self.peer=LineFieldPeerB else self.peer=LineFieldPeerA end\nend)\n");
    setup
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn highlight_field_setup(count: usize) -> String {
    let mut setup = line_field_common(count);
    setup.push_str("driver.peerA=LineFieldPeerA\ndriver.peerB=LineFieldPeerB\ndriver:SetScript('OnUpdate',function(self)\nLineFieldTicks=LineFieldTicks+1\nself.HighlightTexture=nil\nif LineFieldTicks%2==1 then self.HighlightTexture=self.peerB else self.HighlightTexture=self.peerA end\nend)\n");
    setup
}
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn line_field_tick_visits(env: &crate::lua_api::WowLuaEnv, ticks: u32) -> u64 {
    env.state()
        .borrow()
        .widgets
        .heartbeat_relation_visits
        .set(0);
    let before: f64 = env.eval("return LineFieldTicks").unwrap();
    for _ in 0..ticks {
        env.fire_on_update(0.016).unwrap();
    }
    let after: f64 = env.eval("return LineFieldTicks").unwrap();
    assert!(
        after - before >= f64::from(ticks),
        "visible driver must run each field-assignment tick"
    );
    env.state().borrow().widgets.heartbeat_relation_visits.get()
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn deferred_line_env(setup: &str, lines: usize) -> crate::lua_api::WowLuaEnv {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.set_screen_size(1024.0, 768.0);
    env.exec(setup).unwrap();
    env.state().borrow_mut().ensure_layout_rects();
    env.exec("LineFieldHidden:SetWidth(200)").unwrap();
    env.state()
        .borrow()
        .widgets
        .heartbeat_relation_visits
        .set(0);
    env.fire_on_update(0.016).unwrap();
    let visits = env.state().borrow().widgets.heartbeat_relation_visits.get();
    assert!(
        visits >= lines as u64,
        "first deferred evaluation must visit the line consumers: {visits}"
    );
    assert!(!frame_valid(&env, "LineFieldHidden"));
    env
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn run_highlight_field_ticks(env: &crate::lua_api::WowLuaEnv, ticks: u32) -> (u64, u64) {
    {
        let state = env.state();
        let sim = state.borrow();
        sim.widgets.heartbeat_relation_visits.set(0);
        sim.widgets.heartbeat_deferred_wakes.set(0);
    }
    let before: f64 = env.eval("return LineFieldTicks").unwrap();
    for _ in 0..ticks {
        env.fire_on_update(0.016).unwrap();
    }
    let after: f64 = env.eval("return LineFieldTicks").unwrap();
    assert!(after - before >= f64::from(ticks));
    let state = env.state();
    let sim = state.borrow();
    (
        sim.widgets.heartbeat_relation_visits.get(),
        sim.widgets.heartbeat_deferred_wakes.get(),
    )
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn highlight_named_unrelated_field_assignment_does_not_wake_deferred_roots() {
    const SHALLOW: usize = 10;
    const DEEP: usize = 20;
    let shallow = deferred_line_env(&highlight_field_setup(SHALLOW), SHALLOW);
    let deep = deferred_line_env(&highlight_field_setup(DEEP), DEEP);
    let (shallow_visits, shallow_wakes) = run_highlight_field_ticks(&shallow, 4);
    let (deep_visits, deep_wakes) = run_highlight_field_ticks(&deep, 4);
    assert_eq!(
        shallow_wakes, 0,
        "unrelated highlight fields must not wake deferred roots"
    );
    assert_eq!(
        deep_wakes, 0,
        "unrelated highlight fields must not wake deferred roots"
    );
    assert_eq!(
        shallow_visits, 0,
        "unrelated highlight fields must not rescan consumers"
    );
    assert_eq!(
        deep_visits, 0,
        "unrelated highlight fields must not rescan consumers"
    );
    assert!(!frame_valid(&shallow, "LineFieldHidden"));
    assert!(!frame_valid(&deep, "LineFieldHidden"));
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn hidden_line_work_is_not_revisited_for_unrelated_field_assignment() {
    const LINES: usize = 24;
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.set_screen_size(1024.0, 768.0);
    env.exec(&line_field_setup(LINES)).unwrap();
    env.state().borrow_mut().ensure_layout_rects();
    env.exec("LineFieldHidden:SetWidth(200)").unwrap();
    env.state()
        .borrow()
        .widgets
        .heartbeat_relation_visits
        .set(0);
    env.fire_on_update(0.016).unwrap();
    let first = env.state().borrow().widgets.heartbeat_relation_visits.get();
    assert!(
        first >= LINES as u64,
        "first deferred evaluation must visit the line consumers: {first}"
    );
    assert!(!frame_valid(&env, "LineFieldHidden"));
    let visits = line_field_tick_visits(&env, 4);
    assert_eq!(visits, 0, "field assignments must not wake deferred roots");
    assert!(!frame_valid(&env, "LineFieldHidden"));
}

#[cfg(feature = "retail-12-1-0")]
fn resize_chain_setup(depth: usize) -> String {
    let mut setup = String::from(
        "local box=CreateFrame('Frame','ResizeChainBox',UIParent)\nbox:SetSize(200,50)\nbox:SetPoint('TOPLEFT',UIParent,'TOPLEFT',100,-100)\nlocal previous=nil\n",
    );
    for index in 1..=depth {
        setup.push_str(&format!(
            "local child{index}=CreateFrame('Frame','ResizeChainChild{index}',box)\nchild{index}:SetSize(100,20)\n"
        ));
        if index == 1 {
            setup.push_str(&format!(
                "child{index}:SetPoint('TOPLEFT',UIParent,'TOPLEFT',0,0)\n"
            ));
        } else {
            setup.push_str(&format!(
                "child{index}:SetPoint('TOPLEFT',child{0},'TOPLEFT',0,0)\n",
                index - 1
            ));
        }
    }
    setup.push_str("assert(box:GetRect())\nResizeChainDriver=CreateFrame('Frame','ResizeChainDriver',UIParent)\nResizeChainDriver:SetSize(10,10)\nResizeChainDriver:SetPoint('TOPLEFT',UIParent,'TOPLEFT',0,0)\nResizeChainTicks=0\nResizeChainDriver:SetScript('OnUpdate',function()\nResizeChainTicks=ResizeChainTicks+1\nResizeChainBox:ResizeToBoundsRect()\nResizeChainWidth=ResizeChainBox:GetWidth(true)\nResizeChainHeight=ResizeChainBox:GetHeight(true)\nend)\n");
    setup
}

#[cfg(feature = "retail-12-1-0")]
fn resize_chain_env(depth: usize) -> crate::lua_api::WowLuaEnv {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.set_screen_size(1024.0, 768.0);
    env.exec(&resize_chain_setup(depth)).unwrap();
    env.state().borrow_mut().ensure_layout_rects();
    let setup_visits = env
        .state()
        .borrow()
        .widgets
        .geometry_pending_chain_nodes
        .get();
    assert!(
        setup_visits > 0,
        "pending-chain counter must observe setup queries"
    );
    env.state()
        .borrow()
        .widgets
        .geometry_pending_chain_nodes
        .set(0);
    env
}

#[cfg(feature = "retail-12-1-0")]
fn resize_chain_work(depth: usize) -> (u64, f64, f64, f64) {
    let env = resize_chain_env(depth);
    env.fire_on_update(0.016).unwrap();
    let visits = env
        .state()
        .borrow()
        .widgets
        .geometry_pending_chain_nodes
        .get();
    let width: f64 = env.eval("return ResizeChainWidth").unwrap();
    let height: f64 = env.eval("return ResizeChainHeight").unwrap();
    let ticks: f64 = env.eval("return ResizeChainTicks").unwrap();
    (visits, width, height, ticks)
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn resize_to_bounds_rect_chain_pending_work_scales_linearly() {
    const SHALLOW: usize = 8;
    const DEEP: usize = 16;
    let (shallow_visits, shallow_w, shallow_h, shallow_ticks) = resize_chain_work(SHALLOW);
    let (deep_visits, deep_w, deep_h, deep_ticks) = resize_chain_work(DEEP);
    assert!(shallow_ticks > 0.0 && deep_ticks > 0.0);
    assert!((shallow_w - 100.0).abs() < 0.01 && (shallow_h - 20.0).abs() < 0.01);
    assert!((deep_w - 100.0).abs() < 0.01 && (deep_h - 20.0).abs() < 0.01);
    assert!(
        deep_visits <= 2 * shallow_visits,
        "pending-chain node visits must scale linearly: {shallow_visits} -> {deep_visits}"
    );
}

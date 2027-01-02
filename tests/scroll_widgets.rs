//! Tests for ScrollFrame, Slider, and ScrollBar widgets.
//!
//! These tests cover scroll widgets and their templates from Blizzard_SharedXML.

use crate::common;

use common::env_with_shared_xml;
#[cfg(feature = "gui")]
use sim_gui::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
use wow_ui_sim::lua_api::WowLuaEnv;

#[path = "scroll_widgets/callback_registry.rs"]
mod callback_registry;
#[path = "scroll_widgets/script_bindings.rs"]
mod script_bindings;
#[path = "scroll_widgets/xml_arguments.rs"]
mod xml_arguments;

#[cfg(feature = "gui")]
fn scroll_content_quad_bounds(env: &WowLuaEnv) -> (f32, f32, f32, f32) {
    env.set_screen_size(800.0, 600.0);
    let buckets = {
        let mut state = env.state().borrow_mut();
        state.ensure_layout_rects();
        state.get_strata_buckets().unwrap().clone()
    };
    let state = env.state().borrow();
    let batch = build_quad_batch_for_registry(
        RegistryQuadBatchParams::new(&state.widgets, (800.0, 600.0), &buckets)
            .root_name(Some("ScrollQuadViewport")),
    );
    let solid: Vec<_> = batch
        .vertices
        .iter()
        .filter(|vertex| {
            vertex.tex_index == -1
                && vertex.color[0] > 0.9
                && vertex.color[1] < 0.1
                && vertex.color[3] > 0.0
        })
        .collect();
    assert!(
        !solid.is_empty(),
        "content color texture should emit visible vertices"
    );
    (
        solid
            .iter()
            .map(|vertex| vertex.position[0])
            .fold(f32::INFINITY, f32::min),
        solid
            .iter()
            .map(|vertex| vertex.position[1])
            .fold(f32::INFINITY, f32::min),
        solid
            .iter()
            .map(|vertex| vertex.position[0])
            .fold(f32::NEG_INFINITY, f32::max),
        solid
            .iter()
            .map(|vertex| vertex.position[1])
            .fold(f32::NEG_INFINITY, f32::max),
    )
}

#[cfg(feature = "gui")]
#[test]
fn nested_scroll_viewport_outside_parent_emits_no_visible_content() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        OuterScrollViewport = CreateFrame("ScrollFrame", "OuterScrollViewport", UIParent)
        OuterScrollViewport:SetSize(100, 100)
        OuterScrollViewport:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
        local outerChild = CreateFrame("Frame", nil, OuterScrollViewport)
        outerChild:SetSize(250, 250)
        outerChild:SetPoint("TOPLEFT", OuterScrollViewport, "TOPLEFT")
        OuterScrollViewport:SetScrollChild(outerChild)
        local inner = CreateFrame("ScrollFrame", nil, outerChild)
        inner:SetSize(30, 30)
        inner:SetPoint("TOPLEFT", outerChild, "TOPLEFT", 70, -70)
        local innerChild = CreateFrame("Frame", nil, inner)
        innerChild:SetSize(30, 30)
        innerChild:SetPoint("TOPLEFT", inner, "TOPLEFT")
        inner:SetScrollChild(innerChild)
        local texture = innerChild:CreateTexture(nil, "ARTWORK")
        texture:SetAllPoints()
        texture:SetColorTexture(0, 0, 1, 1)
    "#,
    )
    .unwrap();
    let blue_vertex_count = || {
        env.set_screen_size(800.0, 600.0);
        let buckets = {
            let mut state = env.state().borrow_mut();
            state.ensure_layout_rects();
            state.get_strata_buckets().unwrap().clone()
        };
        let state = env.state().borrow();
        let batch = build_quad_batch_for_registry(
            RegistryQuadBatchParams::new(&state.widgets, (800.0, 600.0), &buckets)
                .root_name(Some("OuterScrollViewport")),
        );
        batch
            .vertices
            .iter()
            .filter(|vertex| {
                vertex.tex_index == -1
                    && vertex.color[2] > 0.9
                    && vertex.color[0] < 0.1
                    && vertex.color[3] > 0.0
            })
            .count()
    };
    assert!(blue_vertex_count() > 0, "nested content starts visible");
    env.exec("OuterScrollViewport:SetHorizontalScroll(-100); OuterScrollViewport:SetVerticalScroll(-100)").unwrap();
    assert_eq!(
        blue_vertex_count(),
        0,
        "disjoint nested viewport must clip all content"
    );
}

#[cfg(feature = "gui")]
#[test]
fn scroll_offsets_translate_emitted_content_quads_on_both_axes_without_drift() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        ScrollQuadViewport = CreateFrame("ScrollFrame", "ScrollQuadViewport", UIParent)
        ScrollQuadViewport:SetSize(100, 100)
        ScrollQuadViewport:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
        local child = CreateFrame("Frame", nil, ScrollQuadViewport)
        child:SetSize(200, 200)
        child:SetPoint("TOPLEFT", ScrollQuadViewport, "TOPLEFT")
        ScrollQuadViewport:SetScrollChild(child)
        local external = CreateFrame("Frame", nil, child)
        external:SetSize(20, 20)
        external:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 70, -70)
        local texture = external:CreateTexture(nil, "ARTWORK")
        texture:SetAllPoints()
        texture:SetColorTexture(1, 0, 0, 1)
    "#,
    )
    .unwrap();

    assert_eq!(scroll_content_quad_bounds(&env), (70.0, 70.0, 90.0, 90.0));
    env.exec(
        "ScrollQuadViewport:SetHorizontalScroll(40); ScrollQuadViewport:SetVerticalScroll(40)",
    )
    .unwrap();
    assert_eq!(scroll_content_quad_bounds(&env), (30.0, 30.0, 50.0, 50.0));
    env.exec(
        "ScrollQuadViewport:SetHorizontalScroll(40); ScrollQuadViewport:SetVerticalScroll(40)",
    )
    .unwrap();
    assert_eq!(scroll_content_quad_bounds(&env), (30.0, 30.0, 50.0, 50.0));
    env.exec("ScrollQuadViewport:SetHorizontalScroll(0); ScrollQuadViewport:SetVerticalScroll(0)")
        .unwrap();
    assert_eq!(scroll_content_quad_bounds(&env), (70.0, 70.0, 90.0, 90.0));
}

#[cfg(feature = "gui")]
#[test]
fn scaled_scroll_child_offsets_move_visible_quads_in_screen_pixels() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        ScrollQuadViewport = CreateFrame("ScrollFrame", "ScrollQuadViewport", UIParent)
        ScrollQuadViewport:SetSize(100, 100)
        ScrollQuadViewport:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
        local child = CreateFrame("Frame", nil, ScrollQuadViewport)
        child:SetSize(100, 100)
        child:SetScale(2)
        child:SetPoint("TOPLEFT", ScrollQuadViewport, "TOPLEFT")
        ScrollQuadViewport:SetScrollChild(child)
        local texture = child:CreateTexture(nil, "ARTWORK")
        texture:SetSize(10, 10)
        texture:SetPoint("TOPLEFT", child, "TOPLEFT", 30, -30)
        texture:SetColorTexture(1, 0, 0, 1)
    "#,
    )
    .unwrap();

    assert_eq!(scroll_content_quad_bounds(&env), (80.0, 80.0, 100.0, 100.0));
    env.exec(
        "ScrollQuadViewport:SetHorizontalScroll(10); ScrollQuadViewport:SetVerticalScroll(10)",
    )
    .unwrap();
    assert_eq!(scroll_content_quad_bounds(&env), (60.0, 60.0, 80.0, 80.0));
}

#[test]
fn region_is_mouse_over_tracks_scrolled_descendants_not_viewport_chrome() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(800.0, 600.0);
    env.exec(
        r#"
        MouseQueryViewport = CreateFrame("ScrollFrame", nil, UIParent)
        MouseQueryViewport:SetSize(100, 100)
        MouseQueryViewport:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
        MouseQueryViewport:EnableMouse(true)
        local canvas = CreateFrame("Frame", nil, MouseQueryViewport)
        canvas:SetSize(200, 200)
        canvas:SetPoint("TOPLEFT", MouseQueryViewport, "TOPLEFT")
        MouseQueryViewport:SetScrollChild(canvas)
        MouseQueryContent = CreateFrame("Frame", nil, canvas)
        MouseQueryContent:SetSize(20, 20)
        MouseQueryContent:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 70, -70)
        MouseQueryContent:EnableMouse(true)
        MouseQueryDescendant = CreateFrame("Frame", nil, MouseQueryContent)
        MouseQueryDescendant:SetSize(10, 10)
        MouseQueryDescendant:SetPoint("TOPLEFT", MouseQueryContent, "TOPLEFT")
        MouseQueryDescendant:EnableMouse(true)
        MouseQueryChrome = CreateFrame("Frame", nil, MouseQueryViewport)
        MouseQueryChrome:SetSize(20, 20)
        MouseQueryChrome:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 70, -70)
        MouseQueryChrome:EnableMouse(true)
    "#,
    )
    .unwrap();

    let rect: (f64, f64, f64, f64) = env.eval("return MouseQueryContent:GetRect()").unwrap();
    let over = |x, y| {
        env.state().borrow_mut().set_mouse_position(Some((x, y)));
        env.eval::<(bool, bool, bool, bool)>(
            "return MouseQueryContent:IsMouseOver(), MouseQueryDescendant:IsMouseOver(), \
             MouseQueryChrome:IsMouseOver(), MouseQueryViewport:IsMouseOver()",
        )
        .unwrap()
    };

    assert_eq!(over(75.0, 75.0), (true, true, true, true));
    env.exec(
        "MouseQueryViewport:SetHorizontalScroll(40); MouseQueryViewport:SetVerticalScroll(40)",
    )
    .unwrap();
    assert_eq!(over(35.0, 35.0), (true, true, false, true));
    assert_eq!(over(75.0, 75.0), (false, false, true, true));
    env.state()
        .borrow_mut()
        .set_mouse_position(Some((52.0, 40.0)));
    let (outside, inside_margin): (bool, bool) = env
        .eval("return MouseQueryContent:IsMouseOver(), MouseQueryContent:IsMouseOver(0, 0, 0, 3)")
        .unwrap();
    assert_eq!((outside, inside_margin), (false, true));
    assert_eq!(
        env.eval::<(f64, f64, f64, f64)>("return MouseQueryContent:GetRect()")
            .unwrap(),
        rect
    );

    env.exec(
        "MouseQueryViewport:SetHorizontalScroll(40); MouseQueryViewport:SetVerticalScroll(40)",
    )
    .unwrap();
    assert_eq!(over(35.0, 35.0), (true, true, false, true));
    env.exec("MouseQueryViewport:SetHorizontalScroll(0); MouseQueryViewport:SetVerticalScroll(0)")
        .unwrap();
    assert_eq!(over(75.0, 75.0), (true, true, true, true));
    assert_eq!(over(35.0, 35.0), (false, false, false, true));
    assert_eq!(
        env.eval::<(f64, f64, f64, f64)>("return MouseQueryContent:GetRect()")
            .unwrap(),
        rect
    );
}

#[test]
fn region_is_mouse_over_scales_scroll_offset_with_canvas() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(800.0, 600.0);
    env.exec(
        r#"
        ScaledMouseViewport = CreateFrame("ScrollFrame", nil, UIParent)
        ScaledMouseViewport:SetSize(100, 100)
        ScaledMouseViewport:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
        local canvas = CreateFrame("Frame", nil, ScaledMouseViewport)
        canvas:SetSize(100, 100)
        canvas:SetScale(2)
        canvas:SetPoint("TOPLEFT", ScaledMouseViewport, "TOPLEFT")
        ScaledMouseViewport:SetScrollChild(canvas)
        ScaledMouseContent = CreateFrame("Frame", nil, canvas)
        ScaledMouseContent:SetSize(10, 10)
        ScaledMouseContent:SetPoint("TOPLEFT", canvas, "TOPLEFT", 30, -30)
        ScaledMouseContent:EnableMouse(true)
    "#,
    )
    .unwrap();
    let over = |x, y| {
        env.state().borrow_mut().set_mouse_position(Some((x, y)));
        env.eval::<bool>("return ScaledMouseContent:IsMouseOver()")
            .unwrap()
    };
    assert!(over(90.0, 90.0));
    env.exec(
        "ScaledMouseViewport:SetHorizontalScroll(10); ScaledMouseViewport:SetVerticalScroll(10)",
    )
    .unwrap();
    assert!(over(70.0, 70.0));
    assert!(!over(90.0, 90.0));
}

// ============================================================================
// Basic ScrollFrame Tests
// ============================================================================

#[test]
fn test_create_scrollframe_basic() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local sf = CreateFrame("ScrollFrame", "TestScrollFrameBasic", UIParent)
        sf:SetSize(200, 300)
        sf:SetPoint("CENTER")
    "#,
    )
    .unwrap();

    let obj_type: String = env
        .eval("return TestScrollFrameBasic:GetObjectType()")
        .unwrap();
    assert_eq!(obj_type, "ScrollFrame");
}

#[test]
fn scroll_child_replacement_detaches_old_child_without_disturbing_siblings() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local sf = CreateFrame("ScrollFrame", nil, UIParent)
        local sibling = CreateFrame("Frame", nil, sf)
        local old = CreateFrame("Frame", nil, sf)
        local descendant = CreateFrame("Frame", nil, old)
        local new = CreateFrame("Frame", nil, UIParent)
        sf:SetScrollChild(old)
        assert(sf:GetScrollChild() == old and old:GetParent() == sf)

        sf:SetScrollChild(new)
        assert(sf:GetScrollChild() == new, "replacement must be designated")
        assert(old:GetParent() == nil, "replaced child must be detached")
        assert(new:GetParent() == sf, "replacement must be parented to scroll frame")
        assert(descendant:GetParent() == old, "old subtree must remain intact")
        assert(sibling:GetParent() == sf, "unrelated sibling must retain its parent")
        local children = {sf:GetChildren()}
        assert(#children == 2, "scroll frame must contain sibling and replacement only")
        assert((children[1] == sibling and children[2] == new)
            or (children[1] == new and children[2] == sibling))
        "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn scroll_child_rejects_everything_but_a_frame_and_keeps_the_old_child() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local sf = CreateFrame("ScrollFrame", nil, UIParent)
        local old = CreateFrame("Frame", "ScrollChildByName", sf)
        sf:SetScrollChild(old)
        local usage = "bad argument #1 to 'SetScrollChild' (Usage: self:SetScrollChild(scrollChild))"
        local function rejects(...)
            local child = ...
            local ok, message = pcall(function() sf:SetScrollChild(child) end)
            assert(not ok and message:sub(-#usage) == usage, tostring(message))
            assert(sf:GetScrollChild() == old and old:GetParent() == sf)
        end
        assert(not pcall(function() sf:SetScrollChild() end))
        assert(sf:GetScrollChild() == old)
        rejects(nil)
        rejects("ScrollChildByName")
        rejects(sf:CreateTexture())
        rejects(sf:CreateFontString())
        "#,
    )
    .unwrap();
}

#[test]
fn scroll_child_refuses_a_loop_and_leaves_the_tree_alone() {
    let env = WowLuaEnv::new().unwrap();
    // The native Wrath text is unknown; the simulator has its own there.
    env.exec(if cfg!(feature = "client-wrath") {
        "LOOP_TEXT = 'SetScrollChild would create a parent cycle'"
    } else {
        "LOOP_TEXT = 'LoopScroll:SetScrollChild(): Would create a loop adding child %s\\nNo Lua Taint'"
    })
    .unwrap();
    env.exec(
        r#"
        local grandparent = CreateFrame("Frame", "LoopGrandparent", UIParent)
        local parent = CreateFrame("Frame", "LoopParent", grandparent)
        local sf = CreateFrame("ScrollFrame", "LoopScroll", parent)
        local old = CreateFrame("Frame", nil, sf)
        sf:SetScrollChild(old)
        for _, frame in ipairs({ sf, parent, grandparent }) do
            local ok, message = pcall(sf.SetScrollChild, sf, frame)
            local expected = LOOP_TEXT:format(frame:GetName())
            assert(not ok and message:sub(-#expected) == expected, tostring(message))
            assert(sf:GetScrollChild() == old and old:GetParent() == sf)
            assert(sf:GetParent() == parent and parent:GetParent() == grandparent)
            assert(grandparent:GetParent() == UIParent)
        end
        "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn scroll_child_loop_text_names_the_type_and_the_taint_and_stops_at_199_bytes() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local function loopText(sf, child)
            local ok, message = pcall(sf.SetScrollChild, sf, child)
            assert(not ok)
            return message
        end
        local parent = CreateFrame("Button", nil, UIParent)
        local sf = CreateFrame("ScrollFrame", nil, parent)
        local text = "ScrollFrame:SetScrollChild(): Would create a loop adding child "
        assert(loopText(sf, parent) == text .. "Button\nNo Lua Taint")
        local long = CreateFrame("ScrollFrame", ("L"):rep(150), UIParent)
        local full = long:GetName() .. ":SetScrollChild(): Would create a loop adding child " .. long:GetName()
        assert(loopText(long, long) == full:sub(1, 199))
        forceinsecure()
        assert(loopText(sf, sf):match("^" .. text:gsub("[()]", "%%%0") .. "ScrollFrame\nLua Taint: .+$"))
        "#,
    )
    .unwrap();
}

#[test]
fn scroll_child_assignment_replaces_the_anchors_of_the_child() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        local sf = CreateFrame("ScrollFrame", nil, UIParent)
        local child = CreateFrame("Frame")
        child:SetPoint("CENTER")
        child:SetPoint("BOTTOMRIGHT", UIParent, "TOPLEFT", 5, 6)
        sf:SetScrollChild(child)
        assert(child:GetNumPoints() == 1)
        local point, relative, relativePoint, x, y = child:GetPoint(1)
        assert(point == "TOPLEFT" and relative == sf and relativePoint == "TOPLEFT")
        assert(x == 0 and y == 0)
        "##,
    )
    .unwrap();
}

#[test]
fn scroll_child_assignment_returns_nothing_and_the_same_child_changes_nothing() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        local sf = CreateFrame("ScrollFrame", nil, UIParent)
        sf:SetPoint("CENTER")
        sf:SetSize(100, 80)
        local first, child = CreateFrame("Frame", nil, sf), CreateFrame("Frame", nil, sf)
        child:SetSize(30, 20)
        assert(select("#", sf:SetScrollChild(first)) == 0)
        assert(select("#", sf:SetScrollChild(child)) == 0, "replacement")
        local left, bottom, width, height = child:GetRect()
        assert(left and width == 30 and height == 20)
        assert(select("#", sf:SetScrollChild(child)) == 0, "same child")
        local left2, bottom2, width2, height2 = child:GetRect()
        assert(left2 == left and bottom2 == bottom and width2 == width and height2 == height)
        child:ClearAllPoints()
        sf:SetScrollChild(child)
        assert(child:GetNumPoints() == 0, "the same child gets no new anchor")
        assert(sf:GetNumChildren() == 1 and sf:GetChildren() == child)

        child:SetParent(UIParent)
        sf:SetScrollChild(child)
        assert(child:GetParent() == sf, "a child that was moved away comes back")
        "##,
    )
    .unwrap();
}

#[cfg(feature = "client-wrath")]
#[test]
fn scroll_child_nil_clears_designation_and_detaches_old_subtree() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local sf = CreateFrame("ScrollFrame", nil, UIParent)
        sf:SetScale(2)
        sf:SetAlpha(0.5)
        local sibling = CreateFrame("Frame", nil, sf)
        local old = CreateFrame("Frame", nil, sf)
        old:SetScale(0.5)
        old:SetAlpha(0.8)
        local descendant = CreateFrame("Frame", nil, old)
        sf:SetScrollChild(old)
        assert(old:GetEffectiveScale() == sf:GetEffectiveScale() * old:GetScale())
        assert(math.abs(old:GetEffectiveAlpha() - 0.4) < 0.0001)

        sf:SetScrollChild(nil)
        assert(sf:GetScrollChild() == nil, "nil must clear the designation")
        assert(old:GetParent() == nil, "cleared child must be detached")
        assert(descendant:GetParent() == old, "old subtree must remain intact")
        assert(sibling:GetParent() == sf and sf:GetNumChildren() == 1)
        assert(sf:GetChildren() == sibling, "cleared child must leave child enumeration")
        assert(old:GetEffectiveScale() == old:GetScale())
        assert(math.abs(old:GetEffectiveAlpha() - 0.8) < 0.0001)
        "#,
    )
    .unwrap();
}

#[test]
fn scroll_child_same_child_reassignment_keeps_single_parent_link() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local sf = CreateFrame("ScrollFrame", nil, UIParent)
        local sibling = CreateFrame("Frame", nil, sf)
        local child = CreateFrame("Frame", nil, sf)
        sf:SetScrollChild(child)
        sf:SetScrollChild(child)
        assert(sf:GetScrollChild() == child and child:GetParent() == sf)
        assert(sibling:GetParent() == sf and sf:GetNumChildren() == 2)
        local children = {sf:GetChildren()}
        assert((children[1] == sibling and children[2] == child)
            or (children[1] == child and children[2] == sibling))
        "#,
    )
    .unwrap();
}

#[test]
fn test_scrollframe_update_scroll_child_rect_uses_resolved_subtree_bounds() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local sf = CreateFrame("ScrollFrame", "TestScrollFrameRectRefresh", UIParent)
        sf:SetSize(100, 100)
        sf:SetPoint("CENTER")

        local child = CreateFrame("Frame", nil, sf)
        child:SetSize(100, 100)
        child:SetPoint("TOPLEFT", sf, "TOPLEFT", 0, 0)
        sf:SetScrollChild(child)

        local content = CreateFrame("Frame", nil, child)
        content:SetSize(180, 220)
        content:SetPoint("TOPLEFT", child, "TOPLEFT", 0, 0)
    "#,
    )
    .unwrap();

    let before: (f64, f64) = env
        .eval(
            "return TestScrollFrameRectRefresh:GetHorizontalScrollRange(), \
             TestScrollFrameRectRefresh:GetVerticalScrollRange()",
        )
        .unwrap();
    assert_eq!(before, (0.0, 0.0));

    env.exec("TestScrollFrameRectRefresh:UpdateScrollChildRect()")
        .unwrap();
    env.fire_on_update(0.016).unwrap();

    let after: (f64, f64) = env
        .eval(
            "return TestScrollFrameRectRefresh:GetHorizontalScrollRange(), \
             TestScrollFrameRectRefresh:GetVerticalScrollRange()",
        )
        .unwrap();
    assert_eq!(after, (80.0, 120.0));
}

#[test]
fn test_scrollframe_offsets_round_trip_outside_explicit_ranges_and_notify_after_commit() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local sf = CreateFrame("ScrollFrame", "TestScrollFrameOutOfRangeOffsets", UIParent)
        sf:SetSize(100, 100)
        sf:SetPoint("CENTER")
        local child = CreateFrame("Frame", nil, sf)
        child:SetSize(200, 300)
        child:SetPoint("TOPLEFT", sf, "TOPLEFT", 0, 0)
        sf:SetScrollChild(child)
        sf:UpdateScrollChildRect()

        ScrollOffsetEvents = {}
        sf:SetScript("OnHorizontalScroll", function(self, offset)
            table.insert(ScrollOffsetEvents, {"h", offset, self:GetHorizontalScroll(), self:GetVerticalScroll()})
        end)
        sf:SetScript("OnVerticalScroll", function(self, offset)
            table.insert(ScrollOffsetEvents, {"v", offset, self:GetHorizontalScroll(), self:GetVerticalScroll()})
        end)
    "#,
    )
    .unwrap();

    env.fire_on_update(0.016).unwrap();

    let ranges: (f64, f64) = env
        .eval(
            "return TestScrollFrameOutOfRangeOffsets:GetHorizontalScrollRange(), \
             TestScrollFrameOutOfRangeOffsets:GetVerticalScrollRange()",
        )
        .unwrap();
    assert_eq!(ranges, (100.0, 200.0));

    env.exec(
        r#"
        local sf = TestScrollFrameOutOfRangeOffsets
        sf:SetVerticalScroll(-50)
        sf:SetVerticalScroll(-50)
        sf:SetHorizontalScroll(999)
        sf:SetHorizontalScroll(999)
        sf:SetVerticalScroll(999)
        sf:SetVerticalScroll(999)
        sf:SetHorizontalScroll(-50)
        sf:SetHorizontalScroll(-50)
    "#,
    )
    .unwrap();

    let (horizontal, vertical, notifications): (f64, f64, String) = env
        .eval(
            r#"
            local events = {}
            for _, event in ipairs(ScrollOffsetEvents) do
                table.insert(events, table.concat(event, ":"))
            end
            local sf = TestScrollFrameOutOfRangeOffsets
            return sf:GetHorizontalScroll(), sf:GetVerticalScroll(), table.concat(events, "|")
        "#,
        )
        .unwrap();
    assert_eq!((horizontal, vertical), (-50.0, 999.0));
    assert_eq!(
        notifications,
        "v:-50:0:-50|h:999:999:-50|v:999:999:999|h:-50:-50:999"
    );
}

#[test]
fn test_scrollframe_offsets_round_trip_with_zero_cached_ranges() {
    let env = WowLuaEnv::new().unwrap();

    let (horizontal_range, vertical_range, horizontal, vertical): (f64, f64, f64, f64) = env
        .eval(
            r#"
            local sf = CreateFrame("ScrollFrame", "TestScrollFrameZeroRangeOffsets", UIParent)
            sf:SetSize(100, 100)
            sf:SetHorizontalScroll(999)
            sf:SetVerticalScroll(-50)
            return sf:GetHorizontalScrollRange(), sf:GetVerticalScrollRange(),
                sf:GetHorizontalScroll(), sf:GetVerticalScroll()
        "#,
        )
        .unwrap();
    assert_eq!((horizontal_range, vertical_range), (0.0, 0.0));
    assert_eq!((horizontal, vertical), (999.0, -50.0));
}

#[test]
fn test_scrollframe_same_offsets_do_not_dirty_render_state() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local sf = CreateFrame("ScrollFrame", "TestScrollFrameNoRenderDirty", UIParent)
        sf:SetSize(100, 100)
        sf:SetHorizontalScroll(25)
        sf:SetVerticalScroll(30)
    "#,
    )
    .unwrap();

    {
        let state = env.state().borrow();
        let _ = state.widgets.take_render_dirty_with_ids();
    }

    env.exec(
        r#"
        TestScrollFrameNoRenderDirty:SetHorizontalScroll(25)
        TestScrollFrameNoRenderDirty:SetVerticalScroll(30)
    "#,
    )
    .unwrap();

    let (dirty_mask, dirty_ids) = {
        let state = env.state().borrow();
        state.widgets.take_render_dirty_with_ids()
    };

    assert_eq!(
        dirty_mask, 0,
        "same scroll offsets should not dirty render state"
    );
    assert!(
        dirty_ids.is_some_and(|ids| ids.is_empty()),
        "same scroll offsets should not enqueue dirty frame IDs"
    );
}

#[test]
fn test_scrollframe_metatable_does_not_advertise_set_max_lines() {
    let env = WowLuaEnv::new().unwrap();

    let has_set_max_lines: bool = env
        .eval(
            r#"
            local sf = CreateFrame("ScrollFrame", "TestScrollFrameSetMaxLinesLeak", UIParent)
            local mt = getmetatable(sf)
            return mt ~= nil and mt.__index ~= nil and mt.__index.SetMaxLines ~= nil
        "#,
        )
        .unwrap();

    assert!(
        !has_set_max_lines,
        "ScrollFrame metatable should not advertise SetMaxLines"
    );
}

// ============================================================================
// FauxScrollFrameTemplate Tests (requires SharedXML)
// ============================================================================

#[test]
fn test_scrollframe_template_creates_scrollbar() {
    let env = env_with_shared_xml();

    env.exec(
        r#"
        local sf = CreateFrame("ScrollFrame", "TestScrollFrameTemplate", UIParent, "FauxScrollFrameTemplate")
        sf:SetSize(200, 300)
    "#,
    )
    .unwrap();

    let has_scrollbar: bool = env
        .eval(&format!(
            "return _G[{:?}] ~= nil",
            common::template_child_name("TestScrollFrameTemplate", "ScrollBar")
        ))
        .unwrap();
    assert!(
        has_scrollbar,
        "ScrollFrame with FauxScrollFrameTemplate should have ScrollBar"
    );
}

#[test]
fn test_scrollbar_has_buttons() {
    let env = env_with_shared_xml();

    env.exec(
        r#"
        local sf = CreateFrame("ScrollFrame", "TestScrollBarButtons", UIParent, "FauxScrollFrameTemplate")
        sf:SetSize(200, 300)
    "#,
    )
    .unwrap();

    let has_up: bool = env
        .eval(&format!(
            "return _G[{:?}] ~= nil",
            common::template_child_name("TestScrollBarButtons", "ScrollBarScrollUpButton")
        ))
        .unwrap();
    let has_down: bool = env
        .eval(&format!(
            "return _G[{:?}] ~= nil",
            common::template_child_name("TestScrollBarButtons", "ScrollBarScrollDownButton")
        ))
        .unwrap();

    assert!(has_up, "ScrollBar should have ScrollUpButton");
    assert!(has_down, "ScrollBar should have ScrollDownButton");
}

#[test]
fn test_scrollbar_has_thumb_texture() {
    let env = env_with_shared_xml();

    env.exec(
        r#"
        local sf = CreateFrame("ScrollFrame", "TestScrollBarThumb", UIParent, "FauxScrollFrameTemplate")
        sf:SetSize(200, 300)
    "#,
    )
    .unwrap();

    let has_thumb: bool = env
        .eval(&format!(
            "return _G[{:?}]:GetThumbTexture() ~= nil",
            common::template_child_name("TestScrollBarThumb", "ScrollBar")
        ))
        .unwrap();
    assert!(has_thumb, "ScrollBar should have ThumbTexture");
}

post_wrath_ui_fixture! {
#[test]
fn scroll_frame_template_bar_sets_the_scroll_percentage() {
    let env = env_with_shared_xml();

    env.exec(
        r#"
        local sf = CreateFrame("ScrollFrame", "PercentageScrollFrame", UIParent, "ScrollFrameTemplate")
        sf:SetSize(200, 100)

        local child = CreateFrame("Frame", nil, sf)
        child:SetSize(200, 200)
        sf:SetScrollChild(child)

        child:SetHeight(240)
        sf.ScrollBar:SetScrollPercentage(0.5, ScrollBoxConstants.NoScrollInterpolation)
        "#,
    )
    .unwrap();

    let scroll_percentage: f64 = env
        .eval("return PercentageScrollFrame.ScrollBar:GetScrollPercentage()")
        .unwrap();
    assert_eq!(scroll_percentage, 0.5);
}
}

// ============================================================================
// ListScrollFrameTemplate Tests (requires SharedXML)
// ============================================================================

post_wrath_ui_fixture! {
#[test]
fn test_scrollbar_track_textures() {
    let env = env_with_shared_xml();

    // ListScrollFrameTemplate (inherits FauxScrollFrameTemplate) adds track textures
    // Note: FauxScrollFrameTemplate itself does NOT have track textures
    env.exec(
        r#"
        local sf = CreateFrame("ScrollFrame", "TestScrollBarTrack", UIParent, "ListScrollFrameTemplate")
        sf:SetSize(200, 300)
    "#,
    )
    .unwrap();

    let has_top: bool = env
        .eval("return TestScrollBarTrack.ScrollBarTop ~= nil")
        .unwrap();
    let has_bot: bool = env
        .eval("return TestScrollBarTrack.ScrollBarBottom ~= nil")
        .unwrap();

    assert!(has_top, "ListScrollFrame should have ScrollBarTop texture");
    assert!(
        has_bot,
        "ListScrollFrame should have ScrollBarBottom texture"
    );
}
}

// ============================================================================
// Basic Slider Tests
// ============================================================================

#[test]
fn test_slider_basic() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local slider = CreateFrame("Slider", "TestSliderBasic", UIParent)
        slider:SetSize(200, 20)
        slider:SetPoint("CENTER")
        slider:SetMinMaxValues(0, 100)
        slider:SetValue(50)
    "#,
    )
    .unwrap();

    let obj_type: String = env.eval("return TestSliderBasic:GetObjectType()").unwrap();
    let min_val: f32 = env
        .eval("return select(1, TestSliderBasic:GetMinMaxValues())")
        .unwrap();
    let max_val: f32 = env
        .eval("return select(2, TestSliderBasic:GetMinMaxValues())")
        .unwrap();

    assert_eq!(obj_type, "Slider");
    assert_eq!(min_val, 0.0);
    assert_eq!(max_val, 100.0);
}

/// The labels come from the stock template; Wrath has no such template.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_slider_has_fontstrings() {
    let env = env_with_shared_xml();

    env.exec(
        r#"
        local slider = CreateFrame("Slider", "TestSliderFontStrings", UIParent, "UISliderTemplateWithLabels")
        slider:SetSize(200, 20)
    "#,
    )
    .unwrap();

    let has_low: bool = env.eval("return TestSliderFontStrings.Low ~= nil").unwrap();
    let has_high: bool = env
        .eval("return TestSliderFontStrings.High ~= nil")
        .unwrap();
    let has_text: bool = env
        .eval("return TestSliderFontStrings.Text ~= nil")
        .unwrap();

    assert!(has_low, "Slider should have Low FontString");
    assert!(has_high, "Slider should have High FontString");
    assert!(has_text, "Slider should have Text FontString");
}

// ============================================================================
// Button Texture Tests (requires SharedXML)
// ============================================================================

#[test]
fn test_scroll_button_has_textures() {
    let env = env_with_shared_xml();

    env.exec(
        r#"
        local sf = CreateFrame("ScrollFrame", "TestScrollBtnTex", UIParent, "FauxScrollFrameTemplate")
        sf:SetSize(200, 300)
    "#,
    )
    .unwrap();

    // Check that ScrollUpButton has its textures from UIPanelScrollUpButtonTemplate.
    let up_button = common::template_child_name("TestScrollBtnTex", "ScrollBarScrollUpButton");
    let has_normal: bool = env
        .eval(&format!(
            "return _G[{up_button:?}]:GetNormalTexture() ~= nil"
        ))
        .unwrap();
    let has_pushed: bool = env
        .eval(&format!(
            "return _G[{up_button:?}]:GetPushedTexture() ~= nil"
        ))
        .unwrap();
    let has_disabled: bool = env
        .eval(&format!(
            "return _G[{up_button:?}]:GetDisabledTexture() ~= nil"
        ))
        .unwrap();
    let has_highlight: bool = env
        .eval(&format!(
            "return _G[{up_button:?}]:GetHighlightTexture() ~= nil"
        ))
        .unwrap();

    assert!(has_normal, "ScrollUpButton should have Normal texture");
    assert!(has_pushed, "ScrollUpButton should have Pushed texture");
    assert!(has_disabled, "ScrollUpButton should have Disabled texture");
    assert!(
        has_highlight,
        "ScrollUpButton should have Highlight texture"
    );
}

// ============================================================================
// HybridScrollBarTemplate Tests (requires SharedXML)
// ============================================================================

#[cfg(not(feature = "client-wrath"))]
mod hybrid_fixture {
    use super::*;

    pub fn assert_template() {
        let env = env_with_shared_xml();

        env.exec(
        r#"
        local hsb = CreateFrame("Slider", "TestHybridScrollBar", UIParent, "HybridScrollBarTemplate")
        hsb:SetSize(16, 200)
    "#,
    )
    .unwrap();

        // Should have track textures
        let has_thumb: bool = env
            .eval(
                "local thumb = TestHybridScrollBar:GetThumbTexture()
                return thumb ~= nil and TestHybridScrollBar.thumbTexture == thumb",
            )
            .unwrap();
        let has_global_thumb: bool = env
            .eval("return TestHybridScrollBarThumbTexture ~= nil")
            .unwrap();
        let has_top: bool = env
            .eval("return TestHybridScrollBar.ScrollBarTop ~= nil")
            .unwrap();
        let has_mid: bool = env
            .eval("return TestHybridScrollBar.ScrollBarMiddle ~= nil")
            .unwrap();
        let has_bot: bool = env
            .eval("return TestHybridScrollBar.ScrollBarBottom ~= nil")
            .unwrap();

        assert!(has_thumb, "the parentKey of the template is thumbTexture");
        assert!(
            has_global_thumb,
            "HybridScrollBar ThumbTexture should be published as a named global"
        );
        assert!(has_top, "HybridScrollBar should have ScrollBarTop");
        assert!(has_mid, "HybridScrollBar should have ScrollBarMiddle");
        assert!(has_bot, "HybridScrollBar should have ScrollBarBottom");

        // Should have scroll buttons
        let has_up: bool = env
            .eval("return TestHybridScrollBar.ScrollUpButton ~= nil")
            .unwrap();
        let has_down: bool = env
            .eval("return TestHybridScrollBar.ScrollDownButton ~= nil")
            .unwrap();

        assert!(has_up, "HybridScrollBar should have ScrollUpButton");
        assert!(has_down, "HybridScrollBar should have ScrollDownButton");
    }

    pub fn assert_thumb_texture() {
        let env = env_with_shared_xml();
        assert!(
            wow_ui_sim::xml::get_template_chain("HybridScrollBarTemplate")
                .iter()
                .any(|entry| entry.frame.thumb_texture().is_some()),
            "SharedXML should register HybridScrollBarTemplate's inherited ThumbTexture"
        );

        env.exec(
        r#"
        local hsb = CreateFrame("Slider", "TestHybridScrollBarThumbXml", UIParent, "HybridScrollBarTemplate")
        hsb:SetSize(16, 200)
    "#,
    )
    .unwrap();

        let applied: (bool, bool, f32, f32, String) = env
            .eval(
                r#"
        local thumb = TestHybridScrollBarThumbXml:GetThumbTexture()
        return thumb == TestHybridScrollBarThumbXmlThumbTexture,
            TestHybridScrollBarThumbXml.thumbTexture == thumb,
            thumb:GetWidth(),
            thumb:GetHeight(),
            thumb:GetTextureFilePath() or ""
    "#,
            )
            .unwrap();

        assert_eq!(
            applied,
            (
                true,
                true,
                18.0,
                24.0,
                "Interface\\Buttons\\UI-ScrollBar-Knob".to_string()
            )
        );
    }
}

#[cfg(feature = "client-wrath")]
mod hybrid_fixture {
    // INFERRED from cached profile FrameXML, not native 12340 runtime proof.
    use super::*;

    pub fn load_and_create() -> WowLuaEnv {
        let env = WowLuaEnv::new().unwrap();
        let toc_path = wow_ui_sim::client_profile::blizzard_ui_framexml_toc().unwrap();
        let toc = wow_ui_sim::toc::TocFile::parse(
            toc_path.parent().unwrap(),
            // One TOC: the loader deduplicates whole addon directories.
            "UIPanelTemplates.lua\nUIPanelTemplates.xml\nHybridScrollFrame.lua\nHybridScrollFrame.xml\n",
        );
        let loaded = wow_ui_sim::loader::load_addon_from_toc(&env.loader_env(), &toc).unwrap();
        assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
        env.exec(
            r#"
            local sf = CreateFrame("ScrollFrame", "LegacyHybrid", UIParent, "HybridScrollFrameTemplate")
            sf:SetSize(200, 100)
            sf:SetPoint("CENTER")
            sf.buttonHeight = 20
            local bar = CreateFrame("Slider", "LegacyHybridBar", sf, "HybridScrollBarTemplate")
            HybridScrollFrame_Update(sf, 400, 140)
            bar:SetValue(45)
            assert(HybridScrollFrame_GetOffset(sf) == 2)
            assert(sf:GetVerticalScroll() == 5)
            "#,
        )
        .unwrap();
        env
    }

    pub fn assert_template() {
        let env = load_and_create();
        env.exec(
            r#"
            local sf, bar = LegacyHybrid, LegacyHybridBar
            assert(sf.scrollBar == bar)
            assert(bar:GetThumbTexture() == LegacyHybridBarThumbTexture)
            assert(LegacyHybridBarTop:GetParent() == bar)
            assert(LegacyHybridBarMiddle:GetParent() == bar)
            assert(LegacyHybridBarBottom:GetParent() == bar)
            assert(sf.scrollUp == LegacyHybridBarScrollUpButton)
            assert(sf.scrollDown == LegacyHybridBarScrollDownButton)
            assert(sf.scrollUp:IsEnabled() == 1 and sf.scrollDown:IsEnabled() == 1)
            "#,
        )
        .unwrap();
    }

    pub fn assert_thumb_texture() {
        let env = load_and_create();
        let applied: (bool, bool, f32, f32, String) = env
            .eval(
                r#"
                local thumb = LegacyHybridBar:GetThumbTexture()
                return thumb == LegacyHybridBarThumbTexture,
                    LegacyHybridBar.thumbTexture == thumb,
                    thumb:GetWidth(), thumb:GetHeight(), thumb:GetTextureFilePath() or ""
                "#,
            )
            .unwrap();
        assert_eq!(
            applied,
            (
                true,
                true,
                16.0,
                24.0,
                "Interface\\Buttons\\UI-ScrollBar-Knob".to_string()
            )
        );
    }
}

#[test]
fn test_hybrid_scroll_template() {
    hybrid_fixture::assert_template();
}

#[test]
fn test_hybrid_scroll_template_applies_declared_thumb_texture() {
    hybrid_fixture::assert_thumb_texture();
}

// ============================================================================
// TextureKitConstants Tests (requires SharedXML)
// ============================================================================

post_wrath_ui_fixture! {
#[test]
fn test_texture_kit_constants_defined() {
    let env = env_with_shared_xml();

    // TextureKitConstants is defined in TextureUtil.lua (SharedXMLBase).
    // It only loads if Constants.LFG_ROLEConstants is available.
    let defined: bool = env
        .eval("return type(TextureKitConstants) == 'table'")
        .unwrap();
    assert!(
        defined,
        "TextureKitConstants should be defined after loading SharedXML"
    );

    let use_atlas_size: bool = env
        .eval("return TextureKitConstants.UseAtlasSize == true")
        .unwrap();
    assert!(
        use_atlas_size,
        "TextureKitConstants.UseAtlasSize should be true"
    );
}
}

// ============================================================================
// WowScrollBoxList Tests (requires SharedXML)
// ============================================================================

post_wrath_ui_fixture! {
#[test]
fn test_scrollboxlist_creates_child_frames() {
    let env = env_with_shared_xml();

    env.exec(
        r#"
        local sb = CreateFrame("Frame", "TestScrollBoxList", UIParent, "WowScrollBoxList")
        sb:SetSize(300, 400)
        sb:SetPoint("CENTER")
    "#,
    )
    .unwrap();

    // ScrollBoxBaseTemplate creates DragDelegate, ScrollTarget, and Shadows children
    let has_scroll_target: bool = env
        .eval("return TestScrollBoxList.ScrollTarget ~= nil")
        .unwrap();
    assert!(
        has_scroll_target,
        "WowScrollBoxList should have ScrollTarget child"
    );

    let has_shadows: bool = env.eval("return TestScrollBoxList.Shadows ~= nil").unwrap();
    assert!(has_shadows, "WowScrollBoxList should have Shadows child");

    let has_drag_delegate: bool = env
        .eval("return TestScrollBoxList.DragDelegate ~= nil")
        .unwrap();
    assert!(
        has_drag_delegate,
        "WowScrollBoxList should have DragDelegate child"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn test_scrollboxlist_shadows_have_textures() {
    let env = env_with_shared_xml();

    env.exec(
        r#"
        local sb = CreateFrame("Frame", "TestScrollBoxShadows", UIParent, "WowScrollBoxList")
        sb:SetSize(300, 400)
        sb:SetPoint("CENTER")
    "#,
    )
    .unwrap();

    // Shadows frame should have Lower and Upper texture children
    let has_lower: bool = env
        .eval("return TestScrollBoxShadows.Shadows.Lower ~= nil")
        .unwrap();
    let has_upper: bool = env
        .eval("return TestScrollBoxShadows.Shadows.Upper ~= nil")
        .unwrap();

    assert!(has_lower, "Shadows should have Lower texture");
    assert!(has_upper, "Shadows should have Upper texture");
}
}

post_wrath_ui_fixture! {
#[test]
fn test_scrollboxlist_keyvalues() {
    let env = env_with_shared_xml();

    env.exec(
        r#"
        local sb = CreateFrame("Frame", "TestScrollBoxKV", UIParent, "WowScrollBoxList")
        sb:SetSize(300, 400)
    "#,
    )
    .unwrap();

    // ScrollBoxBaseTemplate sets canInterpolateScroll = false
    let can_interpolate: bool = env
        .eval("return TestScrollBoxKV.canInterpolateScroll == false")
        .unwrap();
    assert!(
        can_interpolate,
        "canInterpolateScroll should be false from template KeyValues"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn test_scrollboxlist_mixin_methods() {
    let env = env_with_shared_xml();

    env.exec(
        r#"
        local sb = CreateFrame("Frame", "TestScrollBoxMixin", UIParent, "WowScrollBoxList")
        sb:SetSize(300, 400)
    "#,
    )
    .unwrap();

    // ScrollBoxBaseMixin provides GetScrollTarget
    let has_get_scroll_target: bool = env
        .eval("return type(TestScrollBoxMixin.GetScrollTarget) == 'function'")
        .unwrap();
    assert!(
        has_get_scroll_target,
        "WowScrollBoxList should have GetScrollTarget from ScrollBoxBaseMixin"
    );

    // GetScrollTarget should return the ScrollTarget child
    let target_matches: bool = env
        .eval("return TestScrollBoxMixin:GetScrollTarget() == TestScrollBoxMixin.ScrollTarget")
        .unwrap();
    assert!(
        target_matches,
        "GetScrollTarget() should return the ScrollTarget child frame"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn test_scrollboxlist_rust_children_keys() {
    let env = env_with_shared_xml();

    env.exec(
        r#"
        local sb = CreateFrame("Frame", "TestScrollBoxRust", UIParent, "WowScrollBoxList")
        sb:SetSize(300, 400)
        sb:SetPoint("CENTER")
    "#,
    )
    .unwrap();

    // Verify children_keys are synced to Rust side
    let state = env.state().borrow();
    let registry = &state.widgets;

    let sb_id = registry.get_id_by_name("TestScrollBoxRust");
    assert!(
        sb_id.is_some(),
        "TestScrollBoxRust should exist in registry"
    );
    let sb_id = sb_id.unwrap();

    let sb = registry.get(sb_id).unwrap();
    assert!(
        sb.children_keys.contains_key("ScrollTarget"),
        "Rust children_keys should have ScrollTarget"
    );
    assert!(
        sb.children_keys.contains_key("Shadows"),
        "Rust children_keys should have Shadows"
    );
    assert!(
        sb.children_keys.contains_key("DragDelegate"),
        "Rust children_keys should have DragDelegate"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn test_scrollboxlist_callbacks_and_foreach_frame_are_stateful() {
    let env = env_with_shared_xml();

    let result: String = env
        .eval(
            r#"
            local sb = CreateFrame("Frame", "TestScrollBoxCallbacks", UIParent, "WowScrollBoxList")
            sb:SetSize(300, 400)

            local callbackCalls = 0
            local owner = {}
            local ownerOk = false
            local argsOk = false

            sb:RegisterCallback(ScrollBoxListMixin.Event.OnScroll, function(self, scrollPercentage, visibleExtentPercentage, panExtentPercentage)
                callbackCalls = callbackCalls + 1
                ownerOk = self == owner
                argsOk = scrollPercentage == 0.25 and visibleExtentPercentage == 0.5 and panExtentPercentage == 0.75
            end, owner)

            sb:TriggerEvent(ScrollBoxListMixin.Event.OnScroll, 0.25, 0.5, 0.75)
            sb:UnregisterCallback(ScrollBoxListMixin.Event.OnScroll, owner)
            sb:TriggerEvent(ScrollBoxListMixin.Event.OnScroll, 1, 1, 1)

            local first = CreateFrame("Button", nil, sb.ScrollTarget)
            local second = CreateFrame("Button", nil, sb.ScrollTarget)
            first.GetElementData = function() return { label = "First" } end
            second.GetElementData = function() return { label = "Second" } end

            sb.view = {
                GetFrames = function(self)
                    return { first, second }
                end,
                ForEachFrame = function(self, func)
                    for _, frame in ipairs(self:GetFrames()) do
                        local result = func(frame, frame:GetElementData())
                        if result then
                            return result
                        end
                    end
                end,
            }

            local seen = {}
            local found = sb:ForEachFrame(function(frame, elementData)
                table.insert(seen, elementData.label)
                if elementData.label == "Second" then
                    return frame
                end
            end)

            return table.concat({
                tostring(callbackCalls),
                tostring(ownerOk),
                tostring(argsOk),
                table.concat(seen, ","),
                tostring(found == second),
            }, "|")
        "#,
        )
        .unwrap();

    assert_eq!(result, "1|true|true|First,Second|true");
}
}

post_wrath_ui_fixture! {
#[test]
fn test_scrollboxlist_interpolate_scroll_round_trip() {
    let env = env_with_shared_xml();

    let result: String = env
        .eval(
            r#"
            local sb = CreateFrame("Frame", "TestScrollBoxInterpolate", UIParent, "WowScrollBoxList")
            sb:SetSize(300, 400)

            local initial = tostring(sb:CanInterpolateScroll())
            sb:SetInterpolateScroll(true)
            local enabled = tostring(sb:CanInterpolateScroll())
            sb:SetInterpolateScroll(false)
            local disabled = tostring(sb:CanInterpolateScroll())

            return table.concat({ initial, enabled, disabled, tostring(sb.canInterpolateScroll) }, "|")
        "#,
        )
        .unwrap();

    assert_eq!(result, "false|true|false|false");
}
}

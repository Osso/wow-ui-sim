//! Pins the rect / geometry query family ported from master-era
//! `methods_rect.rs` onto the live rilua registrar. Each test creates
//! a frame, anchors it into UIParent at a known position, then asserts
//! the returned WoW-coord values match the expected layout.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

const SINGLE_POINT_ZERO_SIZE_RECT_PROBE: &str = r##"
local parent = CreateFrame("Frame", "SinglePointRectParent", UIParent)
parent:SetSize(75, 75)
parent:SetPoint("CENTER", UIParent, "CENTER")

local control = CreateFrame("Frame", "SinglePointSizedControl", parent)
control:SetSize(40, 20)
control:SetPoint("TOP")

local target = CreateFrame("Frame", "SinglePointZeroTarget", parent)
target:SetSize(0, 0)
target:SetPoint("TOP")

local child = CreateFrame("Frame", "ChildOfSinglePointZeroTarget", target)
child:SetSize(20, 10)
child:SetAllPoints(target)
child:SetPoint("CENTER")

return select("#", control:GetRect()), select("#", target:GetRect()), select("#", child:GetRect())
"##;

/// Anchor a 100×50 frame at TOPLEFT + (10, -20) and read back every
/// rect query in one eval. The TOPLEFT anchor puts the frame's top
/// edge 20 below the top of UIParent in screen space — which, in the
/// WoW UI coord system (origin bottom-left), means the top edge sits
/// at `screen_height - 20` (before effective-scale division).
#[test]
fn rect_family_returns_consistent_coords_for_topleft_anchored_frame() {
    let env = env();
    let (left, bottom, width, height, get_left, get_right, get_top, get_bottom, cx, cy): (
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
    ) = env
        .eval(
            r#"
            local f = CreateFrame("Frame", "RectProbe", UIParent)
            f:SetSize(100, 50)
            f:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 10, -20)
            local left, bottom, width, height = f:GetRect()
            local get_left = f:GetLeft()
            local get_right = f:GetRight()
            local get_top = f:GetTop()
            local get_bottom = f:GetBottom()
            local cx, cy = f:GetCenter()
            return left, bottom, width, height,
                   get_left, get_right, get_top, get_bottom, cx, cy
            "#,
        )
        .expect("eval should succeed");

    // Position/size come back intact after coord-system conversion.
    assert_eq!(width, 100.0);
    assert_eq!(height, 50.0);
    assert_eq!(left, 10.0, "GetRect.left should match TOPLEFT.x offset");
    assert_eq!(get_left, left);
    assert_eq!(get_right, left + width);
    // GetRect.bottom + height == GetTop.
    assert_eq!(get_top, bottom + height);
    assert_eq!(get_bottom, bottom);
    // Center is mid-rect.
    assert_eq!(cx, left + width / 2.0);
    assert_eq!(cy, bottom + height / 2.0);
}

#[test]
fn get_size_returns_width_height_pair() {
    let env = env();
    let (w, h): (f64, f64) = env
        .eval(
            r#"
            local f = CreateFrame("Frame", "SizeProbe", UIParent)
            f:SetSize(123, 77)
            f:SetPoint("CENTER", UIParent, "CENTER", 0, 0)
            return f:GetSize()
            "#,
        )
        .expect("eval should succeed");
    assert_eq!(w, 123.0);
    assert_eq!(h, 77.0);
}

#[test]
fn scaled_rect_is_unscaled_layout_rect() {
    // When the frame inherits UIParent's effective scale (the default
    // 1.0), GetScaledRect width/height match GetRect's. The bottom
    // edge in GetScaledRect uses screen-space coords (no scale
    // division) so it differs from GetRect.bottom only when scale ≠ 1.
    let env = env();
    let (rect_left, rect_bottom, rect_w, rect_h, scaled_left, scaled_bottom, scaled_w, scaled_h): (
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
    ) = env
        .eval(
            r#"
            local f = CreateFrame("Frame", "ScaledRectProbe", UIParent)
            f:SetSize(40, 30)
            f:SetPoint("BOTTOMLEFT", UIParent, "BOTTOMLEFT", 5, 5)
            local rl, rb, rw, rh = f:GetRect()
            local sl, sb, sw, sh = f:GetScaledRect()
            return rl, rb, rw, rh, sl, sb, sw, sh
            "#,
        )
        .expect("eval should succeed");
    assert_eq!(rect_w, scaled_w);
    assert_eq!(rect_h, scaled_h);
    assert_eq!(rect_left, scaled_left);
    assert_eq!(rect_bottom, scaled_bottom);
}

#[test]
fn invalid_rect_size_getters_return_stored_dimensions() {
    let env = env();
    let (
        width,
        height,
        size_width,
        size_height,
        individual_width,
        individual_height,
        rect_valid,
    ): (f64, f64, f64, f64, f64, f64, bool) = env
        .eval(
            r##"
            local f = CreateFrame("Frame", "UnanchoredProbe", UIParent)
            f:SetSize(100, 50)
            local width, height = f:GetWidth(), f:GetHeight()
            local size_width, size_height = f:GetSize()

            local individual = CreateFrame("Frame", "IndividualSizeProbe", UIParent)
            individual:SetWidth(100)
            individual:SetHeight(50)
            local individual_width, individual_height = individual:GetSize()
            return width, height, size_width, size_height,
                   individual_width, individual_height, f:IsRectValid()
            "##,
        )
        .expect("invalid geometry returns stored size");

    assert_eq!((width, height), (100.0, 50.0));
    assert_eq!((size_width, size_height), (100.0, 50.0));
    assert_eq!((individual_width, individual_height), (100.0, 50.0));
    assert!(!rect_valid);
}

#[test]
fn valid_anchored_size_queries_use_resolved_dimensions() {
    let env = env();
    let (
        width,
        height,
        size_width,
        size_height,
        left,
        bottom,
        rect_width,
        rect_height,
        valid_after,
    ): (f64, f64, f64, f64, f64, f64, f64, f64, bool) = env
        .eval(
            r#"
            local leftTarget = CreateFrame("Frame", "ResolvedSizeLeftTarget", UIParent)
            leftTarget:SetSize(10, 10)
            leftTarget:SetPoint("BOTTOMLEFT", UIParent, "BOTTOMLEFT", 100, 100)
            local rightTarget = CreateFrame("Frame", "ResolvedSizeRightTarget", UIParent)
            rightTarget:SetSize(10, 10)
            rightTarget:SetPoint("BOTTOMLEFT", UIParent, "BOTTOMLEFT", 150, 100)
            local frame = CreateFrame("Frame", "ResolvedSizeProbe", UIParent)
            frame:SetSize(5, 20)
            frame:SetPoint("BOTTOMLEFT", leftTarget, "BOTTOMRIGHT")
            frame:SetPoint("BOTTOMRIGHT", rightTarget, "BOTTOMLEFT")
            local width = frame:GetWidth()
            local height = frame:GetHeight()
            local size_width, size_height = frame:GetSize()
            local left, bottom, rect_width, rect_height = frame:GetRect()
            local valid_after = frame:IsRectValid()
            return width, height, size_width, size_height, left, bottom,
                   rect_width, rect_height, valid_after
            "#,
        )
        .expect("eval should succeed");

    assert!(valid_after);
    assert_eq!(width, 40.0);
    assert_eq!(height, 20.0);
    assert_eq!(size_width, 40.0);
    assert_eq!(size_height, 20.0);
    assert_eq!(left, 110.0);
    assert_eq!(bottom, 100.0);
    assert_eq!(rect_width, 40.0);
    assert_eq!(rect_height, 20.0);
}

#[test]
fn geometry_getter_resolves_dirty_anchor_target_before_dependent() {
    let env = env();
    let (initial_left, moved_left): (f64, f64) = env
        .eval(
            r##"
            local target = CreateFrame("Frame", "DirtyGeometryTarget", UIParent)
            target:SetSize(30, 20)
            target:SetPoint("BOTTOMLEFT", UIParent, "BOTTOMLEFT", 50, 60)
            local child = CreateFrame("Frame", "DirtyGeometryChild", UIParent)
            child:SetSize(10, 12)
            child:SetPoint("BOTTOMLEFT", target, "TOPRIGHT", 5, 7)

            local initial_left = child:GetLeft()
            target:SetSize(50, 20)
            local moved_left = child:GetLeft()
            return initial_left, moved_left
            "##,
        )
        .expect("position query resolves its dirty anchor target first");

    assert_eq!(initial_left, 85.0);
    assert_eq!(moved_left, 105.0);
}

#[test]
fn geometry_getter_uses_clean_cached_anchor_target() {
    let env = env();
    let (target_left, child_left): (f64, f64) = env
        .eval(
            r##"
            local target = CreateFrame("Frame", "CleanGeometryTarget", UIParent)
            target:SetSize(30, 20)
            target:SetPoint("BOTTOMLEFT", UIParent, "BOTTOMLEFT", 50, 60)
            local target_left = target:GetLeft()

            local child = CreateFrame("Frame", "CleanGeometryChild", UIParent)
            child:SetSize(10, 12)
            child:SetPoint("BOTTOMLEFT", target, "TOPRIGHT", 5, 7)
            local child_left = child:GetLeft()
            return target_left, child_left
            "##,
        )
        .expect("position query uses the cached valid anchor target");

    assert_eq!(target_left, 50.0);
    assert_eq!(child_left, 85.0);
}

const CACHED_VALIDITY_DIRTY_TARGET_SCRIPT: &str = r##"
    local target = CreateFrame("Frame", "CachedValidityTarget", UIParent)
    target:SetSize(30, 20)
    target:SetPoint("BOTTOMLEFT", UIParent, "BOTTOMLEFT", 50, 60)
    local child = CreateFrame("Frame", "CachedValidityChild", UIParent)
    child:SetSize(10, 12)
    child:SetPoint("BOTTOMLEFT", target, "TOPRIGHT", 5, 7)
    child:GetLeft()

    target:ClearAllPoints()
    local cached_validity = child:IsRectValid()
    local fallback_width, fallback_height = child:GetSize()
    local invalid_validity = child:IsRectValid()
    return cached_validity, fallback_width, fallback_height, invalid_validity
"##;

#[test]
fn is_rect_valid_reads_cached_flag_without_resolving_dirty_target() {
    let env = env();
    let (cached_validity, width, height, after_query): (bool, f64, f64, bool) = env
        .eval(CACHED_VALIDITY_DIRTY_TARGET_SCRIPT)
        .expect("validity query reads cached state before geometry resolution");

    // ClearAllPoints on the target invalidates the frames anchored to it (answer 372 b).
    assert!(!cached_validity);
    assert_eq!((width, height), (10.0, 12.0));
    assert!(!after_query);
}

const QUERIED_PARENT: &str = r#"
function Anchored(parent, target)
    local frame = CreateFrame('Frame', nil, parent)
    frame:SetPoint('CENTER', target)
    frame:SetSize(5, 5)
    return frame
end
function AssertValid(expected, frames)
    for name, frame in pairs(frames) do
        assert(frame:IsRectValid() == expected, name .. ' ' .. tostring(not expected))
    end
end
"#;

// Answer 372 (a): invalidation follows the anchors, never the parent.
#[test]
fn a_parent_query_keeps_the_rects_anchored_elsewhere_valid() {
    env()
        .exec(&format!(
            r#"{QUERIED_PARENT}
            local parent = CreateFrame('Frame', nil, UIParent)
            local child = Anchored(parent, UIParent)
            local frames = {{ child = child, grandchild = Anchored(child, child),
                outside = Anchored(UIParent, child) }}
            for _, frame in pairs(frames) do frame:GetRect() end
            AssertValid(true, frames)
            parent:GetRect()
            AssertValid(true, frames)
        "#
        ))
        .unwrap();
}

#[test]
fn a_query_of_a_moved_parent_invalidates_the_rects_anchored_to_it() {
    env()
        .exec(&format!(
            r#"{QUERIED_PARENT}
            local parent = Anchored(UIParent, UIParent)
            local other = Anchored(parent, UIParent)
            local child = Anchored(parent, parent)
            local anchored = {{ child = child, grandchild = Anchored(child, child),
                deep = Anchored(other, parent), outside = Anchored(UIParent, parent) }}
            for _, frame in pairs(anchored) do frame:GetRect() end
            other:GetRect()
            parent:SetPoint('CENTER', UIParent, 7, 7)
            parent:GetRect()
            AssertValid(false, anchored)
            AssertValid(true, {{ other = other }})
        "#
        ))
        .unwrap();
}

fn assert_validity_after(change: &str, expected: bool) {
    env()
        .exec(&format!(
            r#"{QUERIED_PARENT}
            local target = Anchored(UIParent, UIParent)
            local frames = {{ target = target, anchored = Anchored(UIParent, target) }}
            for _, frame in pairs(frames) do frame:GetRect() end
            AssertValid(true, frames)
            {change}
            AssertValid({expected}, frames)
        "#
        ))
        .unwrap_or_else(|error| panic!("{change}: {error}"));
}

// Answer 372 (b, d): equal values change nothing.
#[test]
fn equal_values_keep_the_rects_valid() {
    for change in [
        "target:SetWidth(5)",
        "target:SetHeight(5)",
        "target:SetScale(1)",
        "target:SetPoint('CENTER', UIParent)",
    ] {
        assert_validity_after(change, true);
    }
}

// `UpdateUIParentPosition` sets this point during start-up. It must not invalidate the UI.
#[test]
fn the_start_up_point_of_ui_parent_keeps_the_rects_valid() {
    env()
        .exec(&format!(
            r#"{QUERIED_PARENT}
            assert(UIParent:GetNumPoints() == 2 and WorldFrame:GetNumPoints() == 2)
            local frames = {{ anchored = Anchored(UIParent, UIParent) }}
            UIParent:GetRect() frames.anchored:GetRect()
            AssertValid(true, frames)
            UIParent:SetPoint('TOPLEFT', 0, 0)
            AssertValid(true, frames)
            UIParent:SetPoint('TOPLEFT', 0, -40)
            AssertValid(false, frames)
        "#
        ))
        .unwrap();
}

/// `UpdateUIParentPosition` moves the top edge below debug bars and a screen notch.
#[test]
fn a_lower_top_point_makes_ui_parent_less_high() {
    env()
        .exec(
            r#"
            local function Edge(point)
                local frame = CreateFrame('Frame', nil, UIParent)
                frame:SetSize(10, 10)
                frame:SetPoint(point)
                return frame
            end
            local top, bottom = Edge('TOP'), Edge('BOTTOM')
            local function Measure()
                return UIParent:GetWidth(), UIParent:GetHeight(), top:GetTop(), bottom:GetBottom()
            end
            local width, height, topEdge, bottomEdge = Measure()
            UIParent:SetPoint('TOPLEFT', 0, -40)
            for index, expected in ipairs({ width, height - 40, topEdge - 40, bottomEdge }) do
                local value = select(index, Measure())
                assert(math.abs(value - expected) < 0.01, index .. ': ' .. value .. ' for ' .. expected)
            end
            UIParent:SetPoint('TOPLEFT', 0, 0)
            assert(math.abs(UIParent:GetHeight() - height) < 0.01)
        "#,
        )
        .unwrap();
}

#[test]
fn an_anchor_edit_invalidates_the_region_and_the_rects_anchored_to_it() {
    for change in [
        "target:SetPoint('CENTER', UIParent, 1, 0)",
        "target:ClearAllPoints()",
        "target:ClearAllPoints() target:SetPoint('CENTER', UIParent)",
    ] {
        assert_validity_after(change, false);
    }
}

// Answer 372 (d): `SetAllPoints` has no check for equal values.
#[test]
fn a_repeated_set_all_points_invalidates_the_rect() {
    assert_validity_after(
        "target:SetAllPoints(UIParent) target:GetRect() frames.anchored:GetRect()
         AssertValid(true, frames)
         target:SetAllPoints(UIParent)",
        false,
    );
}

// Answer 372 (b): only a changed effective scale invalidates, whatever the anchors are.
#[test]
fn a_scale_change_invalidates_the_children_that_inherit_it() {
    env()
        .exec(&format!(
            r#"{QUERIED_PARENT}
            local parent = Anchored(UIParent, UIParent)
            local inherits = {{ child = Anchored(parent, UIParent) }}
            local ignores = {{ child = Anchored(parent, UIParent) }}
            ignores.child:SetIgnoreParentScale(true)
            for _, frame in ipairs({{ parent, inherits.child, ignores.child }}) do frame:GetRect() end
            AssertValid(true, inherits)
            AssertValid(true, ignores)
            parent:SetScale(2)
            AssertValid(false, inherits)
            AssertValid(true, ignores)
        "#
        ))
        .unwrap();
}

// Answer 372 (c).
#[test]
fn a_child_without_an_anchor_is_never_valid() {
    env()
        .exec(&format!(
            r#"{QUERIED_PARENT}
            local parent = Anchored(UIParent, UIParent)
            local child = CreateFrame('Frame', nil, parent)
            child:SetSize(5, 5)
            AssertValid(false, {{ new = child }})
            parent:GetRect()
            child:GetRect()
            AssertValid(false, {{ queried = child }})
        "#
        ))
        .unwrap();
}

#[test]
fn child_anchored_to_unanchored_parent_uses_its_stored_size() {
    let env = env();
    let (width, height, rect_valid): (f64, f64, bool) = env
        .eval(
            r##"
            local parent = CreateFrame("Frame", "UnanchoredParentProbe", UIParent)
            parent:SetSize(100, 100)

            local child = CreateFrame("Frame", "ChildOfUnanchoredParentProbe", parent)
            child:SetSize(20, 20)
            child:SetPoint("CENTER", parent, "CENTER", 0, 0)

            local width, height = child:GetSize()
            return width, height, child:IsRectValid()
            "##,
        )
        .expect("invalid child geometry returns its own stored size");

    assert_eq!((width, height), (20.0, 20.0));
    assert!(!rect_valid);
}

#[test]
fn sibling_anchor_geometry_does_not_require_a_containment_parent_rect() {
    // INFERRED by R59; retain as simulator coverage, not native proof.

    let env = env();
    let (
        parent_width,
        parent_height,
        left,
        bottom,
        width,
        height,
        target_valid_after,
        child_valid_after,
    ): (f64, f64, f64, f64, f64, f64, bool, bool) = env
        .eval(
            r##"
            local parent = CreateFrame("Frame", "AnchorGroupParent", UIParent)
            parent:SetSize(100, 80)
            local target = CreateFrame("Frame", "AnchorGroupTarget", UIParent)
            target:SetSize(30, 20)
            target:SetPoint("BOTTOMLEFT", UIParent, "BOTTOMLEFT", 50, 60)
            local child = CreateFrame("Frame", "AnchorGroupChild", parent)
            child:SetSize(10, 12)
            child:SetPoint("BOTTOMLEFT", target, "TOPRIGHT", 5, 7)
            local parent_width, parent_height = parent:GetSize()
            local left = child:GetLeft()
            local bottom = child:GetBottom()
            local width = child:GetWidth()
            local height = child:GetHeight()
            local target_valid_after = target:IsRectValid()
            local child_valid_after = child:IsRectValid()
            return parent_width, parent_height, left, bottom, width, height,
                   target_valid_after, child_valid_after
            "##,
        )
        .expect("eval should succeed");

    assert_eq!(parent_width, 100.0);
    assert_eq!(parent_height, 80.0);
    assert_eq!(left, 85.0);
    assert_eq!(bottom, 87.0);
    assert_eq!(width, 10.0);
    assert_eq!(height, 12.0);
    assert!(target_valid_after);
    assert!(child_valid_after);
}

#[test]
fn set_size_and_individual_size_setters_store_the_same_dimensions() {
    let env = env();
    let (
        set_size_raw_width,
        set_size_raw_height,
        individual_raw_width,
        individual_raw_height,
        set_size_width,
        set_size_height,
        individual_width,
        individual_height,
        set_size_size_width,
        set_size_size_height,
        individual_size_width,
        individual_size_height,
    ): (f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64) = env
        .eval(
            r##"
            local set_size = CreateFrame("Frame", "SetSizeEquivalenceProbe", UIParent)
            set_size:SetSize(40, 30)
            set_size:SetPoint("BOTTOMLEFT", UIParent, "BOTTOMLEFT", 10, 20)

            local individual = CreateFrame("Frame", "IndividualSetSizeEquivalenceProbe", UIParent)
            individual:SetWidth(40)
            individual:SetHeight(30)
            individual:SetPoint("BOTTOMLEFT", UIParent, "BOTTOMLEFT", 10, 20)

            local set_size_width, set_size_height = set_size:GetSize()
            local individual_width, individual_height = individual:GetSize()
            return set_size:GetWidth(true), set_size:GetHeight(true),
                   individual:GetWidth(true), individual:GetHeight(true),
                   set_size:GetWidth(), set_size:GetHeight(),
                   individual:GetWidth(), individual:GetHeight(),
                   set_size_width, set_size_height, individual_width, individual_height
            "##,
        )
        .expect("size setters produce queryable geometry");

    assert_eq!(
        (
            set_size_raw_width,
            set_size_raw_height,
            individual_raw_width,
            individual_raw_height,
            set_size_width,
            set_size_height,
            individual_width,
            individual_height,
            set_size_size_width,
            set_size_size_height,
            individual_size_width,
            individual_size_height,
        ),
        (
            40.0, 30.0, 40.0, 30.0, 40.0, 30.0, 40.0, 30.0, 40.0, 30.0, 40.0, 30.0
        )
    );
}

#[test]
fn waypoint_style_fit_content_skips_child_without_queryable_ancestor_chain() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local parent = CreateFrame("Frame", "WaypointFitParentProbe", UIParent)
            parent:SetSize(100, 100)

            local child = CreateFrame("Frame", "WaypointFitChildProbe", parent)
            child:SetSize(20, 20)
            child:SetPoint("CENTER", parent, "CENTER", 0, 0)

            local parentLeft = parent:GetLeft()
            local childLeft = child:GetRect()
            if childLeft then
                return tostring(childLeft - parentLeft)
            end
            return "skipped"
            "#,
        )
        .expect("eval should succeed");
    assert_eq!(result, "skipped");
}

fn centered_fontstring() -> WowLuaEnv {
    let env = env();
    env.exec(
        r#"
        Parent = CreateFrame('Frame', nil, UIParent)
        Parent:SetSize(100,100); Parent:SetPoint('CENTER')
        Text = Parent:CreateFontString(nil,'ARTWORK','GameFontNormal')
        Text:SetPoint('CENTER')
        Minimum = 1
        function CheckEmptyMetrics()
            assert(1 / Text:GetStringWidth() == math.huge, 'expected positive zero string width')
            assert(1 / Text:GetStringHeight() == math.huge, 'expected positive zero string height')
        end
        function CheckCentered(x, y, w, h)
            local cx, cy = Parent:GetCenter()
            local scale = Parent:GetEffectiveScale()
            -- Coordinates round to f32 before the extent is added back here.
            assert(math.abs(x + w/2 - cx * scale) < 0.000125, 'horizontal midpoint moved')
            assert(math.abs(y + h/2 - cy * scale) < 0.000125, 'vertical midpoint moved')
        end
        "#,
    )
    .unwrap();
    env
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn anchored_fresh_fontstring_resolves_with_minimum_height() {
    centered_fontstring()
        .exec(
            r#"
            assert(not Text:IsRectValid(), 'SetPoint must leave a dirty rectangle')
            CheckEmptyMetrics()
            assert(not Text:IsRectValid(), 'metric reads must not resolve geometry')
            local x, y, w, h = Text:GetRect()
            assert(Text:IsRectValid(), 'GetRect did not resolve the rectangle')
            assert(w == Minimum and h == Minimum, ('fresh raw dimensions: %s, %s'):format(w, h))
            CheckCentered(x, y, w, h)
            local sx, sy, sw, sh = Text:GetScaledRect()
            assert(x == sx and y == sy and w == sw and h == sh, 'scale 1 rects differ')
            "#,
        )
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn setting_empty_text_preserves_invalid_and_valid_rects() {
    centered_fontstring()
        .exec(
            r#"
            Text:SetText('')
            assert(not Text:IsRectValid(), 'empty setter resolved a dirty rectangle')
            assert(Text:GetScaledRect() and Text:IsRectValid(), 'control rectangle did not resolve')
            local steady = Parent:CreateFontString(nil, 'ARTWORK', 'GameFontNormal')
            steady:SetPoint('CENTER')
            assert(steady:GetRect() and steady:IsRectValid(), 'fresh control did not resolve')
            steady:SetText('')
            assert(steady:IsRectValid(), 'first empty setter invalidated a valid fresh rectangle')
            Text:SetText('')
            assert(Text:IsRectValid(), 'empty setter invalidated a valid rectangle')
            "#,
        )
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn changed_fontstring_text_invalidates_even_when_size_is_fixed() {
    centered_fontstring()
        .exec(
            r#"
            Text:SetSize(100, 20)
            assert(Text:GetRect() and Text:IsRectValid(), 'control rectangle did not resolve')
            Text:SetText('Delve')
            assert(not Text:IsRectValid(), 'changed text with fixed dimensions did not invalidate')
            assert(Text:GetStringWidth() > 0 and Text:GetStringHeight() > 0, 'text was not measured')
            assert(Text:GetRect() and Text:IsRectValid(), 'GetRect did not resolve changed text')
            Text:SetText('Delve')
            assert(Text:IsRectValid(), 'repeated text invalidated the rectangle')
            "#,
        )
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn formatted_fontstring_keeps_measured_extent_after_font_height_change() {
    centered_fontstring()
        .exec(
            r#"
            Text:SetFontHeight(12)
            Text:SetText('Delve')
            local _, _, oldWidth, oldHeight = Text:GetScaledRect()
            Text:SetFontHeight(36)
            Text:SetFormattedText('%s', 'Delve')
            local _, _, width, height = Text:GetScaledRect()
            assert(width > oldWidth and height > oldHeight,
                ('stale automatic extent: %s x %s -> %s x %s'):format(oldWidth, oldHeight, width, height))
            assert(width == Text:GetStringWidth() and height == Text:GetStringHeight())
            "#,
        )
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn repeated_fontstring_text_keeps_wrapped_height_after_font_height_change() {
    centered_fontstring()
        .exec(
            r#"
            Text:SetWidth(50)
            Text:SetWordWrap(true)
            Text:SetFontHeight(12)
            Text:SetText('Delve Delve')
            local _, _, _, oldHeight = Text:GetScaledRect()
            Text:SetFontHeight(36)
            Text:SetText('Delve Delve')
            local _, _, width, height = Text:GetScaledRect()
            assert(width == 50, 'explicit width changed')
            assert(height > oldHeight and height > Text:GetFontHeight(),
                ('stale or unwrapped height: %s -> %s'):format(oldHeight, height))
            assert(height == Text:GetStringHeight(), 'automatic height differs from wrapped metric')
            "#,
        )
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn fresh_fontstring_stores_empty_formatted_text_without_invalidating_rect() {
    centered_fontstring()
        .exec(
            r#"
            assert(Text:GetText() == nil, 'fresh text is not nil')
            assert(Text:GetRect() and Text:IsRectValid(), 'control rectangle did not resolve')
            Text:SetFormattedText('%s', '')
            assert(Text:GetText() == nil, 'an empty formatted result reads as no text')
            assert(Text:IsRectValid(), 'empty formatted result invalidated geometry')
            "#,
        )
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn fontstring_set_font_updates_automatic_extent_without_a_text_write() {
    centered_fontstring()
        .exec(
            r#"
            Text:SetFontHeight(12)
            Text:SetText('Delve')
            local _, _, oldWidth, oldHeight = Text:GetScaledRect()
            assert(Text:SetFont('Fonts\\FRIZQT__.TTF', 36), 'SetFont failed')
            -- VERIFIED item 47: changed font handle, Retail 0x140824400 / Forever 0x14081e8b0.
            assert(not Text:IsRectValid(), 'font change did not invalidate geometry')
            local _, _, width, height = Text:GetScaledRect()
            assert(width > oldWidth and height > oldHeight, 'font change left a stale extent')
            assert(width == Text:GetStringWidth() and height == Text:GetStringHeight())
            "#,
        )
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn fontstring_rect_multiplies_by_rounded_scale_reciprocal() {
    let (raw, unscaled): (Vec<f64>, Vec<f64>) = centered_fontstring()
        .eval(
            r#"
            Parent:SetScale(1.1)
            Text:ClearAllPoints()
            Text:SetPoint('BOTTOMLEFT', UIParent, 'BOTTOMLEFT', 15, 15)
            Text:SetText('Delve')
            Text:SetText('')
            return {Text:GetScaledRect()}, {Text:GetRect()}
            "#,
        )
        .unwrap();
    // Answer 217: 1 UI unit in the region's own units, so 1.1 in scaled ones.
    let scale = 1.1_f32;
    assert_eq!(raw[2..], [f64::from(scale), f64::from(scale)]);
    let reciprocal = 1.0 / scale;
    let bits: Vec<_> = unscaled
        .iter()
        .map(|&value| (value as f32).to_bits())
        .collect();
    let products: Vec<_> = raw
        .iter()
        .map(|&value| (value as f32 * reciprocal).to_bits())
        .collect();
    assert_eq!(bits, products);
    assert_eq!(bits[0], 0x416f_ffff, "15 by division");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn check_fontstring_text_scale(repeat_text: &str) {
    let env = centered_fontstring();
    env.exec(
        r#"
        Text:SetFontHeight(12)
        Text:SetText('Delve')
        _, _, _, OldHeight = Text:GetScaledRect()
        -- The steps of the letters are whole pixels, so the width is not
        -- doubled: it is that of a font of twice the size.
        local double = Parent:CreateFontString(nil, 'ARTWORK', 'GameFontNormal')
        double:SetFontHeight(24)
        double:SetText('Delve')
        DoubleWidth = double:GetStringWidth()
        Text:SetTextScale(2)
        Invalidated = not Text:IsRectValid()
    "#,
    )
    .unwrap();
    env.exec(repeat_text).unwrap();
    env.exec(
        r#"
        local _, _, w, h = Text:GetScaledRect()
        assert(math.abs(Text:GetStringWidth() - DoubleWidth) < 0.01, 'width of the doubled text')
        assert(Text:GetStringHeight() == 2 * OldHeight, 'height of the doubled text')
        assert(math.abs(w - DoubleWidth) < 0.01 and h == 2 * OldHeight,
            ('stale scaled extent: %s x %s; expected %s x %s'):format(
                w, h, DoubleWidth, 2 * OldHeight))
        assert(Invalidated, 'changed text scale did not invalidate the rectangle')
        Text:SetTextScale(2)
        assert(Text:IsRectValid(), 'equal text scale invalidated the rectangle')
    "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn repeated_fontstring_text_tracks_text_scale() {
    check_fontstring_text_scale("Text:SetText('Delve')");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn first_formatted_fontstring_text_tracks_text_scale() {
    check_fontstring_text_scale("Text:SetFormattedText('%s','Delve')");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn fontstring_word_wrap_preserves_stored_extent_and_rect() {
    let env = fontstring_with_pending_wrap();
    env.exec(
        r#"
        assert(Text:CanWordWrap())
        Text:SetText('Delve Delve')
        assert(Text:IsRectValid() and Text:GetHeight() == OneLine)
        local _, _, w, h = Text:GetScaledRect()
        assert(w == 50 and h == OneLine)
    "#,
    )
    .unwrap();
}

fn fontstring_with_pending_wrap() -> WowLuaEnv {
    let env = centered_fontstring();
    env.exec(
        r#"
        Text:SetFontHeight(12)
        Text:SetWidth(50)
        Text:SetWordWrap(false)
        Text:SetText('Delve Delve')
        _, _, _, OneLine = Text:GetScaledRect()
        Text:SetWordWrap(true)
        assert(Text:IsRectValid() and Text:GetHeight() == OneLine)
        assert(Text:GetHeight(true) > OneLine, 'GetHeight(true) returned the stored height')
    "#,
    )
    .unwrap();
    env
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn fontstring_equal_width_refreshes_stored_height_without_invalidating_rect() {
    fontstring_with_pending_wrap()
        .exec(
            r#"
        Text:SetWidth(50)
        assert(Text:GetHeight() == 2 * OneLine, 'equal width left the stored height stale')
        assert(Text:IsRectValid(), 'equal width invalidated geometry')
        local _, _, w, h = Text:GetScaledRect()
        assert(w == 50 and h == OneLine, 'equal width replaced the resolved rectangle')
        Text:SetWidth(51)
        assert(not Text:IsRectValid(), 'changed width kept geometry valid')
        local _, _, newWidth, newHeight = Text:GetScaledRect()
        assert(newWidth == 51 and newHeight == 2 * OneLine)
    "#,
        )
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn fontstring_non_space_wrap_preserves_stored_extent_and_rect() {
    fontstring_with_pending_wrap()
        .exec(
            r#"
        assert(not Text:CanNonSpaceWrap())
        Text:SetNonSpaceWrap(true)
        assert(Text:CanNonSpaceWrap())
        assert(Text:IsRectValid() and Text:GetHeight() == OneLine)
    "#,
        )
        .unwrap();
}

// SetIndentedWordWrap stores the FontString flag and leaves the rect valid.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn fontstring_indented_word_wrap_keeps_the_rect_valid() {
    fontstring_with_pending_wrap()
        .exec(
            r#"
        assert(not Text:GetIndentedWordWrap())
        Text:SetIndentedWordWrap(true)
        assert(Text:GetIndentedWordWrap(), 'FontString did not store its wrap flag')
        assert(Text:IsRectValid() and Text:GetHeight() == OneLine)
    "#,
        )
        .unwrap();
}

// The same flag through a linked Font object.
#[test]
fn font_object_indented_word_wrap_keeps_the_rect_valid() {
    fontstring_with_pending_wrap()
        .exec(
            r#"
        local Linked = CreateFont('IndentOnlyFont')
        Linked:SetFont(Text:GetFont())
        Text:SetFontObject(Linked)
        -- The link may measure again; set the pending wrap up after it.
        Text:SetWordWrap(false)
        Text:SetText('Delve')
        Text:SetText('Delve Delve')
        _, _, _, OneLine = Text:GetScaledRect()
        Text:SetWordWrap(true)
        assert(Text:IsRectValid() and Text:GetHeight() == OneLine)
        Linked:SetIndentedWordWrap(true)
        assert(Text:GetIndentedWordWrap(), 'the linked flag did not arrive')
        assert(Text:IsRectValid() and Text:GetHeight() == OneLine)
        Linked:SetSpacing(5)
        assert(Text:GetSpacing() == 5, 'the linked spacing did not arrive')
        assert(Text:IsRectValid(), 'linked spacing invalidated the rectangle')
        local _, _, _, height = Text:GetScaledRect()
        assert(height == OneLine, 'linked spacing replaced the rectangle')
    "#,
        )
        .unwrap();
}

// SetMaxLines stores the FontString's own limit and leaves the rect valid.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn fontstring_max_lines_keeps_the_rect_valid() {
    fontstring_with_pending_wrap()
        .exec(
            r#"
        Text:SetMaxLines(1)
        assert(Text:GetMaxLines() == 1)
        assert(Text:IsRectValid() and Text:GetHeight() == OneLine)
    "#,
        )
        .unwrap();
}

#[test]
fn fontstring_spacing_changes_the_height_at_the_next_resolve() {
    centered_fontstring()
        .exec(
            r#"
        Text:SetText('Delve\nDelve')
        local _, _, w, h = Text:GetScaledRect()
        Text:SetSpacing(5)
        assert(Text:IsRectValid(), 'spacing invalidated the rectangle')
        assert(Text:GetHeight() == h and Text:GetWidth(true) == w)
        assert(math.abs(Text:GetStringHeight() - h - 5) < .001, 'the string height kept the old spacing')
        local _, _, rw, rh = Text:GetScaledRect()
        assert(rw == w and rh == h, 'spacing replaced the resolved rectangle')
        Text:SetPoint('CENTER', 1, 0)
        assert(math.abs(Text:GetHeight() - h - 5) < .001, 'the resolve kept the old height')
    "#,
        )
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn check_font_change_invalidates_fixed_rect(change: &str) {
    let env = centered_fontstring();
    env.exec(
        r#"
        Text:SetSize(200, 60)
        Text:SetFontHeight(12)
        Text:SetText('Delve')
        Text:GetScaledRect()
        assert(Text:IsRectValid())
        OldWidth = Text:GetStringWidth()
    "#,
    )
    .unwrap();
    env.exec(change).unwrap();
    env.exec(
        r#"
        assert(not Text:IsRectValid(), 'changed font left the fixed rectangle valid')
        assert(Text:GetStringWidth() > OldWidth, 'changed font did not supply the larger font')
        local _, _, w, h = Text:GetScaledRect()
        assert(w == 200 and h == 60, 'font change replaced explicit dimensions')
    "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn fontstring_set_font_invalidates_fixed_rect() {
    check_font_change_invalidates_fixed_rect(r"Text:SetFont('Fonts\\FRIZQT__.TTF', 24)");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn fontstring_set_font_height_invalidates_fixed_rect() {
    check_font_change_invalidates_fixed_rect("Text:SetFontHeight(24)");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn fontstring_set_font_object_invalidates_only_for_changed_resource() {
    check_font_change_invalidates_fixed_rect(
        r#"
        local same = Text:GetFontObject()
        Text:SetFontObject(same)
        assert(Text:IsRectValid(), 'equal font object invalidated geometry')
        local source = CreateFont('Lane45cFixedFontSource')
        source:SetFont('Fonts\\FRIZQT__.TTF', 24)
        Text:SetFontObject(source)
    "#,
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn fontstring_set_font_object_linked_font_matches_base_snapshot() {
    centered_fontstring()
        .exec(
            r#"
        local s = CreateFont('Lane45dLinkedFontSource')
        s:SetFont('Fonts\\FRIZQT__.TTF', 24)
        local l = CreateFont('Lane45dLinkedFontLink')
        l:SetFontObject(s)
        Text:SetFontObject(l)
        local _, size = Text:GetFont()
        assert(size == 0, ('linked font projected a descriptor: %s'):format(size))
    "#,
        )
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn repeated_fontstring_text_tracks_cleared_horizontal_anchor() {
    centered_fontstring()
        .exec(
            r#"
        Parent:SetWidth(50)
        Text:ClearAllPoints()
        Text:SetPoint('LEFT')
        Text:SetPoint('RIGHT')
        Text:SetText('Delve Delve')
        local _, _, _, wrapped = Text:GetScaledRect()
        Text:ClearPoint('RIGHT')
        Text:SetText('Delve Delve')
        local _, _, _, h = Text:GetScaledRect()
        assert(Text:GetStringHeight() * 2 == wrapped)
        assert(h == Text:GetStringHeight(), ('stale height after ClearPoint: %s'):format(h))
    "#,
        )
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn repeated_fontstring_text_tracks_all_points_wrap() {
    centered_fontstring()
        .exec(
            r#"
        Parent:SetWidth(50)
        Text:SetText('Delve Delve')
        local oneLine = Text:GetHeight(true)
        Text:SetAllPoints(Parent)
        Text:SetText('Delve Delve')
        assert(Text:GetStringHeight() == 2 * oneLine)
        local h = Text:GetHeight(true)
        assert(h == 2 * oneLine, ('stale intrinsic height after SetAllPoints: %s'):format(h))
    "#,
        )
        .unwrap();
}

// Answer 220 (a): the explicit width comes before the width of the anchors, and
// without it the anchors give the width.
#[test]
fn fontstring_raw_size_takes_the_explicit_width_before_the_anchors() {
    centered_fontstring()
        .exec(
            r#"
        Parent:SetWidth(400)
        Text:SetText('Delve Delve')
        local oneLine = Text:GetHeight(true)
        Text:ClearAllPoints()
        Text:SetPoint('LEFT')
        Text:SetPoint('RIGHT')
        assert(Text:GetWidth(true) == 400 and Text:GetHeight(true) == oneLine)
        Text:SetWidth(50)
        assert(Text:GetWidth(true) == 50, Text:GetWidth(true))
        assert(Text:GetHeight(true) == 2 * oneLine, Text:GetHeight(true))
        Text:SetWidth(0)
        assert(Text:GetWidth(true) == 400 and Text:GetHeight(true) == oneLine)
    "#,
        )
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn repeated_fontstring_text_tracks_scale_with_pinned_width() {
    centered_fontstring()
        .exec(
            r#"
        Parent:SetWidth(100)
        Text:ClearAllPoints()
        Text:SetPoint('LEFT')
        Text:SetPoint('RIGHT')
        Text:SetText('Delve Delve')
        local _, _, _, oneLine = Text:GetScaledRect()
        Text:SetScale(2)
        Text:SetText('Delve Delve')
        local _, _, _, h = Text:GetScaledRect()
        assert(Text:GetStringHeight() == 2 * oneLine)
        assert(h == 4 * oneLine, ('stale height after SetScale: %s'):format(h))
    "#,
        )
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn check_fontstring_geometry_input(arrange: &str, change: &str) {
    let env = centered_fontstring();
    env.exec(arrange).unwrap();
    env.exec("Text:SetText('Delve Delve'); Before = Text:GetHeight()")
        .unwrap();
    env.exec(change).unwrap();
    env.exec(
        r#"
        Text:SetText('Delve Delve')
        local measured = Text:GetStringHeight()
        assert(measured == 2 * Before or 2 * measured == Before,
            ('fixture did not change wrap: %s -> %s'):format(Before, measured))
        local h = Text:GetHeight()
        assert(h == measured, ('stale intrinsic height: %s; expected %s'):format(h, measured))
    "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn repeated_fontstring_text_tracks_cleared_points() {
    check_fontstring_geometry_input(
        "Parent:SetWidth(50); Text:ClearAllPoints(); Text:SetPoint('LEFT'); Text:SetPoint('RIGHT')",
        "Text:ClearAllPoints()",
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn repeated_fontstring_text_tracks_reset_anchor_offsets() {
    check_fontstring_geometry_input(
        "Text:ClearAllPoints(); Text:SetPoint('LEFT'); Text:SetPoint('RIGHT', -50, 0)",
        "Text:ClearPointsOffset()",
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn repeated_fontstring_text_tracks_ignored_parent_scale() {
    check_fontstring_geometry_input(
        "Parent:SetWidth(50); Parent:SetScale(2); Text:ClearAllPoints(); Text:SetPoint('LEFT'); Text:SetPoint('RIGHT')",
        "Text:SetIgnoreParentScale(true)",
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn repeated_fontstring_text_tracks_reparented_scale() {
    check_fontstring_geometry_input(
        "Text:ClearAllPoints(); Text:SetPoint('LEFT', Parent); Text:SetPoint('RIGHT', Parent)",
        "local scaled = CreateFrame('Frame', nil, UIParent); scaled:SetScale(2); Text:SetParent(scaled)",
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn repeated_fontstring_text_tracks_width_after_text_to_fit() {
    check_fontstring_geometry_input("Text:SetWidth(50)", "Text:SetTextToFit('Delve Delve')");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn repeated_fontstring_text_tracks_button_font_projection() {
    centered_fontstring().exec(r#"
        local button = CreateFrame('Button', nil, Parent)
        button:SetSize(100, 80)
        button:SetPoint('CENTER')
        button:SetFontString(Text)
        Text:SetFontHeight(12)
        Text:SetText('Delve')
        local previous = Text:GetWidth(true)
        local font = CreateFont('Lane45cLargerFont')
        font:SetFont('Fonts\\FRIZQT__.TTF', 24)
        button:SetNormalFontObject(font)
        Text:SetText('Delve')
        assert(Text:GetStringWidth() > previous)
        local w = Text:GetWidth(true)
        assert(w == Text:GetStringWidth(), ('stale intrinsic width after font projection: %s'):format(w))
    "#).unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn assert_clearing_fontstring_text(argument: &str) {
    centered_fontstring()
        .exec(&format!(
            r#"
            Parent:SetScale(2)
            assert(Text:GetRect() and Text:IsRectValid(), 'control rectangle did not resolve')
            Text:SetText('Delve')
            local dirtied_by_text = not Text:IsRectValid()
            local nx, ny, nw, nh = Text:GetScaledRect()
            assert(Text:IsRectValid(), 'nonempty rectangle did not resolve')
            assert(nw == Text:GetStringWidth() * 2 and nh == Text:GetStringHeight() * 2,
                ('missing measured extent: %s x %s'):format(nw, nh))
            CheckCentered(nx, ny, nw, nh)
            Text:SetText({argument})
            local dirtied_by_clear = not Text:IsRectValid()
            local x, y, w, h = Text:GetScaledRect()
            assert(Text:IsRectValid(), 'cleared rectangle did not resolve')
            assert(w == 2 * Minimum and h == 2 * Minimum, ('cleared raw dimensions: %s, %s'):format(w, h))
            assert(dirtied_by_text and dirtied_by_clear, 'text changes did not invalidate')
            assert(x > nx and y > ny, 'cleared text retained the old edges')
            CheckCentered(x, y, w, h)
            CheckEmptyMetrics()
            local ux, uy, uw, uh = Text:GetRect()
            assert(ux == x/2 and uy == y/2 and uw == w/2 and uh == h/2, 'wrong rect space')
            Text:SetText('')
            assert(Text:IsRectValid(), 'setting empty on cleared text invalidated geometry')
            "#,
        ))
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn clearing_fontstring_with_empty_text_replaces_measured_extent() {
    assert_clearing_fontstring_text("''");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn clearing_fontstring_with_nil_replaces_measured_extent() {
    assert_clearing_fontstring_text("nil");
}

// INFERRED for 12.1.5.70783 from verified 12.1.5.70688 R88az z3: one
// zero-size single-point target and its dependent child have invalid rectangles.
#[test]
fn zero_size_single_point_frame_and_child_rects_are_invalid() {
    let env = env();
    let (control_rect_values, target_rect_values, child_rect_values): (f64, f64, f64) = env
        .eval(SINGLE_POINT_ZERO_SIZE_RECT_PROBE)
        .expect("single-point zero-size rectangle probe should run");

    assert_eq!(control_rect_values, 4.0);
    assert_eq!(target_rect_values, 0.0);
    assert_eq!(child_rect_values, 0.0);
}

/// INFERRED from clean room answer 372: a region is invalid while a target of its anchors is.
/// `SetScrollChild` stores the rectangle of the child at once, before the target resolves.
#[test]
fn a_new_scroll_child_stays_invalid_with_its_anchor_target() {
    env()
        .exec(
            &r#"
        local target = CreateFrame("Frame", nil, UIParent)
        target:SetSize(50, 50)
        target:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
        local scroll = CreateFrame("ScrollFrame", nil, UIParent)
        scroll:SetSize(80, 80)
        scroll:SetPoint("CENTER")
        local child = CreateFrame("Frame", nil, scroll)
        child:SetSize(20, 20)
        child:SetPoint("TOPLEFT", target, "TOPRIGHT")
        local grandchild = CreateFrame("Frame", nil, child)
        grandchild:SetAllPoints()
        local function resolve()
            assert(math.abs(grandchild:GetLeft() - target:GetRight()) < 0.01)
            assert(target:IsRectValid() and child:IsRectValid() and grandchild:IsRectValid())
        end
        local function expect_invalid(step)
            assert(not target:IsRectValid(), step .. ": target")
            assert(not child:IsRectValid(), step .. ": child")
            assert(not grandchild:IsRectValid(), step .. ": grandchild")
        end
        resolve()
        target:SetWidth(60)
        scroll:SetScrollChild(child)
        expect_invalid("new scroll child")
        -- SetScrollChild replaced the anchors of the child.
        child:ClearAllPoints()
        child:SetPoint("TOPLEFT", target, "TOPRIGHT")
        target:SetWidth(70)
        expect_invalid("second change")
        resolve()
        target:SetWidth(90)
        assert(pcall(scroll.SetScrollChild, scroll, nil) == TAKES_NIL, "only Wrath takes nil")
        expect_invalid("nil as scroll child")
    "#
            .replace("TAKES_NIL", &cfg!(feature = "client-wrath").to_string()),
        )
        .unwrap();
}

// Case and slashes of the font path select the same file.
#[test]
fn another_spelling_of_the_font_path_keeps_the_rect_valid() {
    centered_fontstring()
        .exec(
            r#"
        Text:SetFont('Fonts\\FRIZQT__.TTF', 12, '')
        Text:SetText('Delve')
        Text:GetScaledRect()
        assert(Text:IsRectValid())
        Text:SetFont('fonts/frizqt__.ttf', 12, '')
        assert(Text:IsRectValid(), 'another spelling invalidated the rectangle')
        assert(Text:GetFont() == 'fonts/frizqt__.ttf', (Text:GetFont()))
    "#,
        )
        .unwrap();
}

/// A 200×100 parent and one region of each type without a minimum extent.
const REGION_HELPERS: &str = r#"
    Parent = CreateFrame("Frame", nil, UIParent)
    Parent:SetSize(200, 100)
    Parent:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
    Makers = {
        Frame = function() return CreateFrame("Frame", nil, Parent) end,
        Texture = function() return Parent:CreateTexture() end,
        MaskTexture = function() return Parent:CreateMaskTexture() end,
    }
    function near(got, want, what)
        assert(math.abs(got - want) < 0.01, what .. ": " .. tostring(got) .. " ~= " .. want)
    end
    function check_size(r, width, height, what)
        near(r:GetWidth(), width, what .. " GetWidth")
        near(r:GetHeight(), height, what .. " GetHeight")
    end
    function check_rect(r, x, y, width, height, what)
        local got = { r:GetRect() }
        for i, want in ipairs({ x, y, width, height }) do
            near(got[i], want, what .. " GetRect " .. i)
        end
    end
"#;

fn exec_with_regions(probe: &str) {
    let env = env();
    env.exec(REGION_HELPERS).unwrap();
    env.exec(probe).unwrap();
}

#[test]
fn a_negative_size_gives_an_empty_rect_and_keeps_the_stored_value() {
    exec_with_regions(
        r#"
        for kind, make in pairs(Makers) do
            local r = make()
            r:SetPoint("TOPLEFT", Parent, "TOPLEFT", 10, -10)
            r:SetSize(-5, -5)
            check_size(r, 0, 0, kind)
            near(r:GetWidth(true), -5, kind .. " GetWidth(true)")
            near(r:GetHeight(true), -5, kind .. " GetHeight(true)")
            check_rect(r, Parent:GetLeft() + 10, Parent:GetTop() - 5, 0, 0, kind)
            r:ClearAllPoints()
            check_size(r, -5, -5, kind .. " without anchors")
        end
        "#,
    );
}

#[test]
fn a_negative_size_keeps_the_edges_of_a_bottom_right_point() {
    exec_with_regions(
        r#"
        for kind, make in pairs(Makers) do
            local r = make()
            r:SetSize(-5, -5)
            check_size(r, -5, -5, kind .. " never anchored")
            r:SetPoint("BOTTOMRIGHT", Parent, "TOPLEFT", 10, -10)
            check_size(r, 0, 0, kind)
            check_rect(r, Parent:GetLeft() + 15, Parent:GetTop() - 10, 0, 0, kind)
            assert(r:IsRectValid(), kind .. " IsRectValid")
        end
        "#,
    );
}

#[test]
fn an_explicit_size_below_one_stays_without_a_minimum() {
    exec_with_regions(
        r#"
        for kind, make in pairs(Makers) do
            local r = make()
            r:SetPoint("TOPLEFT", Parent, "TOPLEFT", 10, -10)
            r:SetSize(0.5, 0.5)
            check_size(r, 0.5, 0.5, kind)
            check_rect(r, Parent:GetLeft() + 10, Parent:GetTop() - 10.5, 0.5, 0.5, kind)
        end
        "#,
    );
}

#[test]
fn one_anchor_needs_a_size_in_both_dimensions() {
    exec_with_regions(
        r#"
        for kind, make in pairs(Makers) do
            for _, point in ipairs({ "TOPLEFT", "CENTER", "BOTTOMRIGHT" }) do
                for method, size in pairs({ SetWidth = { 20, 0 }, SetHeight = { 0, 20 } }) do
                    local what = kind .. " " .. point .. " " .. method
                    local r = make()
                    r:SetPoint(point)
                    r[method](r, 20)
                    assert(r:GetRect() == nil, what .. " GetRect")
                    assert(not r:IsRectValid(), what .. " IsRectValid")
                    check_size(r, size[1], size[2], what)
                    r:SetSize(20, 20)
                    assert(r:GetRect() and r:IsRectValid(), what .. " with both")
                end
            end
        end
        "#,
    );
}

#[test]
fn a_multi_line_edit_box_needs_only_a_width_beside_one_anchor() {
    exec_with_regions(
        r#"
        local function box(multiLine)
            local b = CreateFrame("EditBox", nil, Parent)
            b:SetAutoFocus(false)
            b:SetMultiLine(multiLine)
            b:SetPoint("TOPLEFT")
            return b
        end
        local many = box(true)
        many:SetWidth(20)
        assert(many:GetRect() and many:IsRectValid(), "multi-line with a width")
        assert(not box(true):IsRectValid(), "multi-line without a width")
        local one = box(false)
        one:SetWidth(20)
        assert(not one:IsRectValid(), "single-line with a width")
        "#,
    );
}

#[test]
fn objects_that_size_themselves_keep_the_rect_with_one_dimension() {
    exec_with_regions(
        r#"
        local kinds = {"Model", "PlayerModel", "GameTooltip", "ScrollingMessageFrame"}
        if select(4, GetBuildInfo()) ~= 30300 then table.insert(kinds, "ModelScene") end
        for _, kind in ipairs(kinds) do
            local f = CreateFrame(kind, nil, Parent)
            f:ClearAllPoints()
            f:SetPoint("TOPLEFT")
            f:SetWidth(20)
            assert(f:GetRect() and f:IsRectValid(), kind)
        end
        "#,
    );
}

#[test]
fn inverted_anchor_edges_give_size_zero() {
    exec_with_regions(
        r#"
        for kind, make in pairs(Makers) do
            local r = make()
            r:SetSize(70, 70)
            r:SetPoint("TOPLEFT", Parent, "TOPLEFT", 50, -50)
            r:SetPoint("BOTTOMRIGHT", Parent, "TOPLEFT", 10, -10)
            check_size(r, 0, 0, kind .. " inverted")
            check_rect(r, Parent:GetLeft() + 50, Parent:GetTop() - 10, 0, 0, kind)
            assert(r:IsRectValid(), kind .. " IsRectValid")
            r:SetPoint("BOTTOMRIGHT", Parent, "TOPLEFT", 50.5, -50.5)
            check_size(r, 0.5, 0.5, kind .. " half a unit")
        end
        "#,
    );
}

#[test]
fn clear_point_keeps_the_rectangles_valid_while_an_anchor_is_left() {
    env()
        .exec(
            r#"
        local f = CreateFrame('Frame', nil, UIParent)
        local g = CreateFrame('Frame', nil, f)
        f:SetSize(40, 20)
        f:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 0, 0)
        f:SetPoint('BOTTOMRIGHT', UIParent, 'BOTTOMRIGHT', 0, 0)
        g:SetAllPoints(f)
        g:GetRect()
        assert(f:IsRectValid() and g:IsRectValid(), 'setup')
        f:ClearPoint('TOP')
        assert(f:GetNumPoints() == 2, 'a point that is not set')
        local oldWidth, oldHeight = g:GetSize()
        f:ClearPoint('TOPLEFT')
        assert(f:GetNumPoints() == 1)
        assert(f:IsRectValid() and g:IsRectValid(), 'one anchor is left')
        local _, _, width, height = g:GetRect()
        assert(width == oldWidth and height == oldHeight, 'the old rectangle stays')
        f:SetSize(50, 30)
        _, _, width, height = g:GetRect()
        assert(width == 50 and height == 30, 'a change uses the anchor that is left')
        f:ClearPoint('BOTTOMRIGHT')
        assert(not f:IsRectValid() and not g:IsRectValid(), 'no anchor is left')
    "#,
        )
        .unwrap();
}

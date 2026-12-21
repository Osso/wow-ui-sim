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

    // ClearAllPoints on the target invalidates reverse dependents only on
    // Retail (cleanroom-answer-1: Forever size/scale bodies do not walk
    // frames anchored to this frame; its ClearAllPoints body is unknown).
    if wow_ui_sim::client_profile::ACTIVE != wow_ui_sim::client_profile::ClientProfile::WowForever {
        assert_eq!(
            cached_validity,
            wow_ui_sim::client_profile::ACTIVE != wow_ui_sim::client_profile::ClientProfile::Retail
        );
    }
    assert_eq!((width, height), (10.0, 12.0));
    assert!(!after_query);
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

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn centered_fontstring() -> WowLuaEnv {
    let env = env();
    let minimum = f64::from(f32::from_bits(0x3a4c_cccd));
    env.exec(&format!(
        r#"
        Parent = CreateFrame('Frame', nil, UIParent)
        Parent:SetSize(100,100); Parent:SetPoint('CENTER')
        Text = Parent:CreateFontString(nil,'ARTWORK','GameFontNormal')
        Text:SetPoint('CENTER')
        Minimum = {minimum}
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
        "#
    ))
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
            assert(h == Minimum and w >= Minimum, ('fresh raw dimensions: %s, %s'):format(w, h))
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
            assert(Text:GetText() == '', 'empty formatted result was not stored')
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
    let (raw_width, raw_height, width, height): (f64, f64, f64, f64) = centered_fontstring()
        .eval(
            r#"
            Parent:SetScale(1.1)
            Text:SetText('Delve')
            Text:SetText('')
            local _, _, w, h = Text:GetScaledRect()
            local _, _, uw, uh = Text:GetRect()
            return w, h, uw, uh
            "#,
        )
        .unwrap();
    let minimum = f64::from(f32::from_bits(0x3a4c_cccd));
    let scaled_minimum = f64::from(f32::from_bits(0x3a3a_2e8b));
    assert_eq!((raw_width, raw_height), (minimum, minimum));
    assert_eq!((width, height), (scaled_minimum, scaled_minimum));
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
            assert(w == Minimum and h == Minimum, ('cleared raw dimensions: %s, %s'):format(w, h))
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

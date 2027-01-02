#![cfg(feature = "gui")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::widget::AnchorPoint;

#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

// WM63 O17:20-41 applies to Retail and PTR.
fn native_tooltip_anchors() -> bool {
    matches!(
        wow_ui_sim::client_profile::ACTIVE,
        wow_ui_sim::client_profile::ClientProfile::Retail
            | wow_ui_sim::client_profile::ClientProfile::Ptr
    )
}

fn prepare_tooltip_layout(env: &WowLuaEnv) {
    use wow_ui_sim::render::font::WowFontSystem;

    let mut state = env.state().borrow_mut();
    sim_gui::iced_app::tooltip::prepare_tooltip_layout(&mut state);
}

fn update_tooltip_layout(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
}

fn load_clamped_tooltip_env() -> WowLuaEnv {
    let env = tooltip_full_env_helpers::setup_full_env();
    let is_clamped: bool = env
        .eval("return GameTooltip:IsClampedToScreen()")
        .expect("loaded GameTooltip clamp state");
    assert!(is_clamped, "GameTooltip must inherit screen clamping");
    env
}

#[test]
fn an_unknown_anchor_type_selects_left_without_a_warning() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local owner = CreateFrame("Frame", "BadAnchorOwner", UIParent)
        GameTooltip:SetOwner(owner, "INVALID_ANCHOR")
    "#,
    )
    .unwrap();

    let anchor: String = env.eval("return GameTooltip:GetAnchorType()").unwrap();
    assert_eq!(anchor, "ANCHOR_LEFT");

    let state = env.state().borrow();
    let has_warning = state
        .lua_errors
        .iter()
        .any(|error| error.contains("INVALID_ANCHOR"));
    assert!(!has_warning, "{:?}", state.lua_errors);
}

#[test]
fn test_valid_anchor_type_no_warning() {
    let env = WowLuaEnv::new().unwrap();

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }
    env.exec(
        r#"
        local owner = CreateFrame("Frame", "GoodAnchorOwner", UIParent)
        GameTooltip:SetOwner(owner, "ANCHOR_RIGHT")
    "#,
    )
    .unwrap();

    let anchor: String = env.eval("return GameTooltip:GetAnchorType()").unwrap();
    assert_eq!(anchor, "ANCHOR_RIGHT");

    let state = env.state().borrow();
    let has_anchor_warning = state
        .lua_errors
        .iter()
        .any(|e| e.contains("invalid anchor type"));
    assert!(
        !has_anchor_warning,
        "Valid anchor should not produce a warning"
    );
}

#[test]
fn test_anchor_cursor_custom_offsets() {
    let env = WowLuaEnv::new().unwrap();

    env.state().borrow_mut().mouse_position = Some((100.0, 200.0));
    env.exec(
        r#"
        local owner = CreateFrame("Frame", "CursorOffOwner", UIParent)
        GameTooltip:SetOwner(owner, "ANCHOR_CURSOR", 10, 30)
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let frame = state.widgets.get(gt_id).unwrap();

    assert_eq!(frame.anchors.len(), 1);
    let anchor = &frame.anchors[0];
    assert!(
        (anchor.x_offset
            - if native_tooltip_anchors() {
                100.0
            } else {
                110.0
            })
        .abs()
            < 0.1
    );
    assert!(
        (anchor.y_offset
            - if native_tooltip_anchors() {
                state.screen_height - 200.0
            } else {
                230.0
            })
        .abs()
            < 0.1
    );
}

#[test]
fn test_anchor_cursor_default_offset_when_none_specified() {
    let env = WowLuaEnv::new().unwrap();

    env.state().borrow_mut().mouse_position = Some((50.0, 100.0));
    env.exec(
        r#"
        local owner = CreateFrame("Frame", "CursorDefOwner", UIParent)
        GameTooltip:SetOwner(owner, "ANCHOR_CURSOR")
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let frame = state.widgets.get(gt_id).unwrap();

    let anchor = &frame.anchors[0];
    assert!((anchor.x_offset - 50.0).abs() < 0.1);
    assert!(
        (anchor.y_offset
            - if native_tooltip_anchors() {
                state.screen_height - 100.0
            } else {
                120.0
            })
        .abs()
            < 0.1
    );
}

#[test]
fn test_non_cursor_anchor_uses_offsets() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local owner = CreateFrame("Frame", "OffsetOwner", UIParent)
        owner:SetSize(100, 30)
        owner:SetPoint("CENTER")
        GameTooltip:SetOwner(owner, "ANCHOR_RIGHT", 5, 10)
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let frame = state.widgets.get(gt_id).unwrap();

    let anchor = &frame.anchors[0];
    assert_eq!(anchor.point, AnchorPoint::BottomLeft);
    assert_eq!(anchor.relative_point, AnchorPoint::TopRight);
    assert!((anchor.x_offset - 5.0).abs() < 0.1);
    assert!((anchor.y_offset - 10.0).abs() < 0.1);
}

#[test]
fn test_tooltip_layout_is_clamped_to_viewport_edges() {
    let env = load_clamped_tooltip_env();

    {
        let mut state = env.state().borrow_mut();
        state.screen_width = 400.0;
        state.screen_height = 300.0;
        state.widgets.clear_all_layout_rects();
    }

    env.exec(
        r#"
        local owner = CreateFrame("Frame", "ClampOwner", UIParent)
        owner:SetSize(10, 10)
        owner:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 390, 290)
        GameTooltip:SetOwner(owner, "ANCHOR_RIGHT")
        GameTooltip:AddLine("A tooltip line wide enough to overflow the viewport")
        GameTooltip:AddLine("Second line to ensure some height")
        -- SetOwner hides the tooltip; shown state enables glyph-backed sizing.
        GameTooltip:Show()
    "#,
    )
    .unwrap();

    prepare_tooltip_layout(&env);
    update_tooltip_layout(&env);

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let rect = state
        .widgets
        .get(gt_id)
        .and_then(|frame| frame.layout_rect)
        .unwrap();

    assert!(
        rect.x >= 0.0,
        "Tooltip left edge is outside viewport: rect={rect:?}, screen={}x{}",
        state.screen_width,
        state.screen_height
    );
    assert!(
        rect.y >= 0.0,
        "Tooltip top edge is outside viewport: rect={rect:?}, screen={}x{}",
        state.screen_width,
        state.screen_height
    );
    assert!(
        rect.x + rect.width <= state.screen_width + 0.1,
        "Tooltip right edge is outside viewport: rect={rect:?}, screen={}x{}, right={}",
        state.screen_width,
        state.screen_height,
        rect.x + rect.width
    );
    assert!(
        rect.y + rect.height <= state.screen_height + 0.1,
        "Tooltip bottom edge is outside viewport: rect={rect:?}, screen={}x{}, bottom={}",
        state.screen_width,
        state.screen_height,
        rect.y + rect.height
    );
}

#[test]
fn test_tooltip_layout_is_clamped_to_top_left_viewport_edge() {
    let env = load_clamped_tooltip_env();

    {
        let mut state = env.state().borrow_mut();
        state.screen_width = 400.0;
        state.screen_height = 300.0;
        state.widgets.clear_all_layout_rects();
    }

    env.exec(
        r#"
        local owner = CreateFrame("Frame", "ClampTopLeftOwner", UIParent)
        owner:SetSize(10, 10)
        owner:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 5, 5)
        GameTooltip:SetOwner(owner, "ANCHOR_TOPLEFT", -20, -15)
        GameTooltip:AddLine("A tooltip line wide enough to overflow the left edge")
        GameTooltip:AddLine("Second line to ensure some height")
        GameTooltip:Show()
    "#,
    )
    .unwrap();

    prepare_tooltip_layout(&env);
    update_tooltip_layout(&env);

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let rect = state
        .widgets
        .get(gt_id)
        .and_then(|frame| frame.layout_rect)
        .unwrap();

    assert!(rect.x >= 0.0, "Tooltip should clamp inside the left edge");
    assert!(rect.y >= 0.0, "Tooltip should clamp inside the top edge");
}

/// No frame sizes a shown tooltip: the text of a row and a new row wait for `Show`.
#[test]
fn a_shown_tooltip_keeps_its_size_until_show() {
    let env = WowLuaEnv::new().unwrap();
    let size = || -> (f64, f64) {
        prepare_tooltip_layout(&env);
        env.eval("return GameTooltip:GetWidth(), GameTooltip:GetHeight()")
            .unwrap()
    };
    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetPoint("CENTER")
        GameTooltip:AddLine("Short")
        GameTooltip:Show()
        "#,
    )
    .unwrap();
    let shown = size();
    env.exec(r#"GameTooltipTextLeft1:SetText("A much longer text in the first row")"#)
        .unwrap();
    assert_eq!(size(), shown, "the text of a row");
    env.exec(r#"GameTooltip:AddLine("Second")"#).unwrap();
    assert_eq!(size(), shown, "a new row");
    env.exec("GameTooltip:Show()").unwrap();
    let sized = size();
    assert!(
        sized.0 > shown.0 && sized.1 > shown.1,
        "{shown:?} {sized:?}"
    );
}

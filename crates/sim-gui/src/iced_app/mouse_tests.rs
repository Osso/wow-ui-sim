use super::test_support::*;
use super::*;
use crate::iced_app::{CanvasMessage, Message, SecondaryButton};
use wow_ui_sim::screen::ScreenKind;

#[cfg(feature = "retail-12-1-0")]
#[path = "mouse_tests/forbidden_aspects.rs"]
mod forbidden_aspects;

#[cfg(feature = "retail-12-1-0")]
#[path = "mouse_tests/aura_tooltip_motion.rs"]
mod aura_tooltip_motion;

#[cfg(feature = "simulated-mouse-input")]
#[path = "mouse_tests/simulate_mouse.rs"]
mod simulate_mouse;

#[path = "mouse_tests/secondary_buttons.rs"]
mod secondary_buttons;

#[test]
fn window_size_outside_release_ends_game_drag_without_clicking() {
    let mut app = build_test_app(ScreenKind::Game);
    setup_pass_through_test_frames(&app);
    app.env
        .borrow()
        .exec(
            r#"
            __outside_drag_stops = 0
            __outside_drag_receives = 0
            PassThroughChild:RegisterForDrag("LeftButton")
            PassThroughChild:SetScript("OnDragStart", function() end)
            PassThroughChild:SetScript("OnDragStop", function()
                __outside_drag_stops = __outside_drag_stops + 1
            end)
            PassThroughChild:SetScript("OnReceiveDrag", function()
                __outside_drag_receives = __outside_drag_receives + 1
            end)
            "#,
        )
        .unwrap();
    rebuild_hittable_cache(&app);
    let inside = Point::new(150.0, 150.0);
    app.handle_mouse_move(inside);
    app.handle_mouse_down(inside);
    app.handle_right_mouse_down(inside);
    app.handle_mouse_move(Point::new(165.0, 150.0));
    assert_eq!(app.drag_button, Some("LeftButton"));
    assert!(app.secondary_presses[SecondaryButton::Right as usize].is_some());

    let _ = app.update(Message::CanvasEvent(
        CanvasMessage::SecondaryMouseUpOutside(SecondaryButton::Right),
    ));
    let buttons = app.env.borrow().state().borrow().mouse_buttons;
    assert!(buttons.left);
    assert!(!buttons.right);
    assert!(app.secondary_presses[SecondaryButton::Right as usize].is_none());
    assert_eq!(app.drag_button, Some("LeftButton"));

    let _ = app.update(Message::CanvasEvent(CanvasMessage::MouseUpOutside));
    let env = app.env.borrow();
    let (stopped, received): (i32, i32) = env
        .eval("return __outside_drag_stops, __outside_drag_receives")
        .unwrap();
    assert_eq!((stopped, received), (1, 0));
    assert_eq!(read_pass_through_counters(&app), (0.0, 0.0, 0.0, 0.0));
    let state = env.state().borrow();
    assert!(!state.mouse_buttons.any_down());
    assert!(state.active_drag_frame.is_none());
    assert!(state.active_slider_thumb_drag_frame.is_none());
    assert!(app.mouse_down_frame.is_none());
    assert!(app.mouse_down_pos.is_none());
    assert_eq!(app.drag_button, None);
}

#[test]
fn mouse_focus_order_tracks_gui_hover_after_raise_and_lower() {
    let mut app = build_test_app(ScreenKind::Game);

    {
        let env = app.env.borrow();
        env.exec(
            r#"
            MouseFocusLow = CreateFrame("Frame", nil, UIParent)
            MouseFocusLow:SetAllPoints(UIParent)
            MouseFocusLow:SetFrameStrata("DIALOG")
            MouseFocusLow:SetFrameLevel(1)
            MouseFocusLow:EnableMouse(true)
            MouseFocusLow:Show()

            MouseFocusHigh = CreateFrame("Frame", nil, UIParent)
            MouseFocusHigh:SetAllPoints(UIParent)
            MouseFocusHigh:SetFrameStrata("DIALOG")
            MouseFocusHigh:SetFrameLevel(10)
            MouseFocusHigh:EnableMouse(true)
            MouseFocusHigh:Show()
            "#,
        )
        .expect("mouse focus frame setup should succeed");

        let raw_levels: (f64, f64) = env
            .eval("return MouseFocusLow:GetFrameLevel(), MouseFocusHigh:GetFrameLevel()")
            .expect("raw frame levels should be readable");
        assert_eq!(raw_levels, (1.0, 10.0));
    }

    rebuild_hittable_cache(&app);
    let cursor = Point::new(400.0, 300.0);

    let _ = app.update(Message::CanvasEvent(CanvasMessage::MouseMove(cursor)));
    let before_focus: bool = app
        .env
        .borrow()
        .eval("return GetMouseFoci()[1] == MouseFocusHigh")
        .expect("before Raise mouse focus query should succeed");
    assert!(before_focus);

    app.env
        .borrow()
        .exec("MouseFocusLow:Raise()")
        .expect("low frame Raise should succeed");
    let _ = app.update(Message::CanvasEvent(CanvasMessage::MouseMove(cursor)));
    let after_raise_focus: bool = app
        .env
        .borrow()
        .eval("return GetMouseFoci()[1] == MouseFocusHigh")
        .expect("after low Raise mouse focus query should succeed");
    assert!(after_raise_focus);

    app.env
        .borrow()
        .exec("MouseFocusHigh:Lower()")
        .expect("high frame Lower should succeed");
    let _ = app.update(Message::CanvasEvent(CanvasMessage::MouseMove(cursor)));
    let after_lower_focus: bool = app
        .env
        .borrow()
        .eval("return GetMouseFoci()[1] == MouseFocusHigh")
        .expect("after high Lower mouse focus query should succeed");
    assert!(after_lower_focus);

    app.env
        .borrow()
        .exec("MouseFocusLow:Hide(); MouseFocusHigh:Hide()")
        .expect("mouse focus frames should hide");
    let _ = app.update(Message::CanvasEvent(CanvasMessage::MouseMove(cursor)));

    let focus_cleared: bool = app
        .env
        .borrow()
        .eval("return GetMouseFoci()[1] == nil")
        .expect("cleared mouse focus should be readable");
    assert!(focus_cleared);
}

#[cfg(feature = "client-mists")]
#[test]
fn mists_main_menu_micro_button_click_opens_game_menu() {
    let app = build_test_app(ScreenKind::Game);
    load_blizzard_game_ui_for_mouse_test(&app);
    app.env
        .borrow()
        .exec("MainMenuMicroButton:Click()")
        .expect("MainMenuMicroButton click should run");

    let shown: bool = app
        .env
        .borrow()
        .eval("return GameMenuFrame and GameMenuFrame:IsShown() or false")
        .expect("GameMenuFrame visibility should be readable");
    assert!(shown, "MainMenuMicroButton click should open GameMenuFrame");
}

#[test]
fn mouse_wheel_dispatch_requires_frame_mouse_wheel_enabled() {
    let mut app = build_test_app(ScreenKind::Game);

    {
        let env = app.env.borrow();
        env.exec(
            r#"
            MouseWheelDispatchFrame = CreateFrame("Frame", "MouseWheelDispatchFrame", UIParent)
            MouseWheelDispatchFrame:SetSize(100, 100)
            MouseWheelDispatchFrame:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
            MouseWheelDispatchFrame:EnableMouse(true)
            MouseWheelDispatchFrame:SetScript("OnMouseWheel", function(_, delta)
                __wheel_delta = (__wheel_delta or 0) + delta
            end)
            -- SetScript switched the wheel on.
            MouseWheelDispatchFrame:EnableMouseWheel(false)
            __wheel_delta = 0
            "#,
        )
        .expect("test frame setup should succeed");
    }

    rebuild_hittable_cache(&app);
    app.handle_mouse_move(Point::new(150.0, 150.0));
    app.handle_scroll(0.0, -1.0);

    let not_delivered: f64 = app
        .env
        .borrow()
        .eval("return __wheel_delta")
        .expect("wheel delta query should succeed");
    assert_eq!(
        not_delivered, 0.0,
        "mouse wheel scripts should not fire while mouse wheel is disabled"
    );

    {
        let env = app.env.borrow();
        env.exec("MouseWheelDispatchFrame:EnableMouseWheel(true)")
            .expect("enabling mouse wheel should succeed");
    }

    rebuild_hittable_cache(&app);
    app.handle_mouse_move(Point::new(150.0, 150.0));
    app.handle_scroll(0.0, -1.0);

    let delivered: f64 = app
        .env
        .borrow()
        .eval("return __wheel_delta")
        .expect("wheel delta query should succeed");
    assert_eq!(
        delivered, -1.0,
        "mouse wheel scripts should fire once the frame enables mouse wheel"
    );
}
#[test]
fn drag_start_can_transfer_to_delegate_and_abort_before_mouse_up() {
    let mut app = build_test_app(ScreenKind::Game);

    {
        let env = app.env.borrow();
        env.exec(
            r#"
            DragSourceFrame = CreateFrame("Frame", "DragSourceFrame", UIParent)
            DragSourceFrame:SetSize(100, 100)
            DragSourceFrame:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
            DragSourceFrame:EnableMouse(true)
            DragSourceFrame:SetScript("OnDragStart", function(self)
                self:InterceptStartDrag(DragDelegateFrame)
                DragDelegateFrame:AbortDrag()
            end)

            DragDelegateFrame = CreateFrame("Frame", "DragDelegateFrame", UIParent)
            DragDelegateFrame:SetScript("OnDragStop", function()
                __drag_stop_calls = (__drag_stop_calls or 0) + 1
            end)

            __drag_stop_calls = 0
            "#,
        )
        .expect("drag test frame setup should succeed");
    }

    rebuild_hittable_cache(&app);
    app.handle_mouse_move(Point::new(150.0, 150.0));
    app.handle_mouse_down(Point::new(150.0, 150.0));
    app.handle_mouse_move(Point::new(170.0, 170.0));

    let active_drag_frame = app.env.borrow().state().borrow().active_drag_frame;
    assert_eq!(
        active_drag_frame, None,
        "AbortDrag during OnDragStart should clear the active drag frame immediately"
    );

    let delegate_dragging: bool = app
        .env
        .borrow()
        .eval("return DragDelegateFrame:IsDragging()")
        .expect("delegate dragging query should succeed");
    assert!(
        !delegate_dragging,
        "delegate should not report dragging after AbortDrag clears the transfer"
    );

    app.handle_mouse_up(Point::new(170.0, 170.0));

    let drag_stop_calls: f64 = app
        .env
        .borrow()
        .eval("return __drag_stop_calls")
        .expect("drag stop count query should succeed");
    assert_eq!(
        drag_stop_calls, 0.0,
        "mouse up should not fire OnDragStop after AbortDrag already cleared the drag"
    );
}
const MOVING_DRAG_SETUP_LUA: &str = r#"
    MovingDragFrame = CreateFrame("Frame", "MovingDragFrame", UIParent)
    MovingDragFrame:SetSize(100, 100)
    MovingDragFrame:SetPoint("CENTER", UIParent, "TOPLEFT", 150, -150)
    MovingDragFrame:SetMovable(true)
    MovingDragFrame:EnableMouse(true)
    MovingDragFrame:RegisterForDrag("LeftButton")
    MovingDragFrame:SetScript("OnDragStart", function(self)
        self:StartMoving()
    end)
"#;

type MovingDragPoint = (i64, String, String, String, f64, f64);

/// Retail ordinary movement anchors to the guarded coordinate root, which is
/// never published as a relative frame (VERIFIED R88n.5r-q3.1,
/// docs/layout-system.md). Other profiles keep the parent target.
fn expected_moving_drag_target() -> &'static str {
    if wow_ui_sim::widget::clamp_geometry::uses_retail_clamp_producers() {
        "nil"
    } else {
        "UIParent"
    }
}

fn read_moving_drag_point(app: &App, frame: &str) -> MovingDragPoint {
    let script = format!(
        "local point, relativeTo, relativePoint, x, y = {frame}:GetPoint(1)
        local relativeName = relativeTo and relativeTo:GetName() or 'nil'
        return {frame}:GetNumPoints(), point, relativeName, relativePoint, x, y"
    );
    app.env
        .borrow()
        .eval(&script)
        .expect("moving drag anchor query should succeed")
}

fn drag_from_to(app: &mut App, from: f32, to: f32) {
    rebuild_hittable_cache(app);
    app.handle_mouse_move(Point::new(from, from));
    app.handle_mouse_down(Point::new(from, from));
    app.handle_mouse_move(Point::new(to, to));
}

#[test]
fn moving_drag_updates_frame_anchor_to_follow_mouse() {
    let mut app = build_test_app(ScreenKind::Game);
    app.env
        .borrow()
        .exec(MOVING_DRAG_SETUP_LUA)
        .expect("moving drag frame setup should succeed");
    drag_from_to(&mut app, 150.0, 170.0);

    let (num_points, point, relative_to, relative_point, x, y) =
        read_moving_drag_point(&app, "MovingDragFrame");
    assert_eq!(
        num_points, 1,
        "moving drag should collapse anchors to one point"
    );
    assert_eq!(point, "TOPLEFT", "moving drag should re-anchor by TOPLEFT");
    assert_eq!(relative_to, expected_moving_drag_target());
    assert_eq!(relative_point, "TOPLEFT");
    assert_eq!(x, 120.0, "mouse delta should advance the frame x offset");
    assert_eq!(y, -120.0, "mouse delta should advance the frame y offset");
}
#[test]
fn scaled_moving_drag_converts_screen_delta_to_anchor_offset() {
    let mut app = build_test_app(ScreenKind::Game);
    let env = app.env.borrow();
    env.exec(
        r#"
        ScaledMovingDragFrame = CreateFrame("Frame", "ScaledMovingDragFrame", UIParent)
        ScaledMovingDragFrame:SetSize(100, 100)
        ScaledMovingDragFrame:SetScale(0.5)
        ScaledMovingDragFrame:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
        ScaledMovingDragFrame:SetMovable(true)
        ScaledMovingDragFrame:EnableMouse(true)
        ScaledMovingDragFrame:RegisterForDrag("LeftButton")
        ScaledMovingDragFrame:SetScript("OnDragStart", function(self) self:StartMoving() end)
        "#,
    )
    .expect("scaled moving drag frame setup should succeed");
    drop(env);
    rebuild_hittable_cache(&app);
    app.handle_mouse_move(Point::new(75.0, 75.0));
    app.handle_mouse_down(Point::new(75.0, 75.0));
    app.handle_mouse_move(Point::new(95.0, 95.0));
    let (x, y): (f64, f64) = app
        .env
        .borrow()
        .eval("local _, _, _, x, y = ScaledMovingDragFrame:GetPoint(1); return x, y")
        .expect("scaled moving drag anchor query should succeed");
    assert_eq!(x, 140.0, "20 screen pixels should become 40 UI units");
    assert_eq!(y, -140.0, "20 screen pixels should become 40 UI units");
}

const DELEGATED_DRAG_SETUP_LUA: &str = r#"
    DelegatedDragParent = CreateFrame("Frame", "DelegatedDragParent", UIParent)
    DelegatedDragParent:SetSize(100, 100)
    DelegatedDragParent:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
    DelegatedDragParent:SetMovable(true)

    DelegatedDragSelection = CreateFrame("Frame", "DelegatedDragSelection", DelegatedDragParent)
    DelegatedDragSelection:SetAllPoints()
    DelegatedDragSelection:EnableMouse(true)
    DelegatedDragSelection:RegisterForDrag("LeftButton")
    DelegatedDragSelection:SetScript("OnDragStart", function()
        DelegatedDragParent:StartMoving()
    end)
    DelegatedDragSelection:SetScript("OnDragStop", function()
        DelegatedDragParent:StopMovingOrSizing()
    end)
"#;

/// The drag belongs to the frame that got `OnDragStart`, also while another frame moves.
#[test]
fn the_source_of_a_drag_is_dragging_while_another_frame_moves() {
    let mut app = build_test_app(ScreenKind::Game);
    app.env
        .borrow()
        .exec(DELEGATED_DRAG_SETUP_LUA)
        .expect("delegated drag frame setup should succeed");
    let dragging = |app: &App| {
        app.env
            .borrow()
            .eval::<(bool, bool)>(
                "return DelegatedDragSelection:IsDragging(), DelegatedDragParent:IsDragging()",
            )
            .expect("dragging query should succeed")
    };
    drag_from_to(&mut app, 120.0, 140.0);
    assert_eq!(dragging(&app), (true, false));
    app.env
        .borrow()
        .exec("DelegatedDragParent:StopMovingOrSizing()")
        .expect("stop should succeed");
    assert_eq!(dragging(&app), (true, false), "the button is still down");
    app.handle_mouse_move(Point::new(180.0, 180.0));
    let (.., x, _) = read_moving_drag_point(&app, "DelegatedDragParent");
    assert_eq!(x, 120.0, "the frame stays after the stop");
    app.handle_mouse_up(Point::new(180.0, 180.0));
    assert_eq!(dragging(&app), (false, false));
}

#[test]
fn drag_start_on_child_moves_parent_started_by_handler() {
    let mut app = build_test_app(ScreenKind::Game);
    app.env
        .borrow()
        .exec(DELEGATED_DRAG_SETUP_LUA)
        .expect("delegated drag frame setup should succeed");
    drag_from_to(&mut app, 120.0, 140.0);

    let (_, point, relative_to, relative_point, x, y) =
        read_moving_drag_point(&app, "DelegatedDragParent");
    assert_eq!(point, "TOPLEFT");
    assert_eq!(relative_to, expected_moving_drag_target());
    assert_eq!(relative_point, "TOPLEFT");
    assert_eq!(x, 120.0, "parent started by child drag should move in x");
    assert_eq!(y, -120.0, "parent started by child drag should move in y");
}

const CLAMPED_MOVING_DRAG_SETUP_LUA: &str = r#"
    ClampedMovingDragFrame = CreateFrame("Frame", "ClampedMovingDragFrame", UIParent)
    ClampedMovingDragFrame:SetSize(100, 100)
    ClampedMovingDragFrame:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 10, -10)
    ClampedMovingDragFrame:SetMovable(true)
    ClampedMovingDragFrame:SetClampedToScreen(true)
    ClampedMovingDragFrame:EnableMouse(true)
    ClampedMovingDragFrame:RegisterForDrag("LeftButton")
    ClampedMovingDragFrame:SetScript("OnDragStart", function(self)
        self:StartMoving()
    end)
"#;

#[test]
fn moving_drag_clamps_frame_to_screen_when_enabled() {
    let mut app = build_test_app(ScreenKind::Game);
    app.env
        .borrow()
        .exec(CLAMPED_MOVING_DRAG_SETUP_LUA)
        .expect("clamped moving drag frame setup should succeed");
    drag_from_to(&mut app, 20.0, -80.0);

    let (_, point, relative_to, relative_point, x, y) =
        read_moving_drag_point(&app, "ClampedMovingDragFrame");
    assert_eq!(point, "TOPLEFT");
    assert_eq!(relative_to, expected_moving_drag_target());
    assert_eq!(relative_point, "TOPLEFT");
    assert_eq!(
        x, 0.0,
        "clamped moving drag should not move past the left edge"
    );
    assert_eq!(
        y, 0.0,
        "clamped moving drag should not move past the top edge"
    );
}

#[test]
fn stop_moving_or_sizing_marks_dragged_frame_user_placed() {
    let mut app = build_test_app(ScreenKind::Game);

    {
        let env = app.env.borrow();
        env.exec(
            r#"
            UserPlacedDragFrame = CreateFrame("Frame", "UserPlacedDragFrame", UIParent)
            UserPlacedDragFrame:SetSize(100, 100)
            UserPlacedDragFrame:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 50, -50)
            UserPlacedDragFrame:SetMovable(true)
            UserPlacedDragFrame:EnableMouse(true)
            UserPlacedDragFrame:RegisterForDrag("LeftButton")
            UserPlacedDragFrame:SetScript("OnDragStart", function(self)
                self:StartMoving()
            end)
            UserPlacedDragFrame:SetScript("OnDragStop", function(self)
                self:StopMovingOrSizing()
            end)
            "#,
        )
        .expect("user placed drag frame setup should succeed");
    }

    rebuild_hittable_cache(&app);
    app.handle_mouse_move(Point::new(60.0, 60.0));
    app.handle_mouse_down(Point::new(60.0, 60.0));
    app.handle_mouse_move(Point::new(90.0, 90.0));
    app.handle_mouse_up(Point::new(90.0, 90.0));

    let user_placed: bool = app
        .env
        .borrow()
        .eval(
            r#"
            return UserPlacedDragFrame:IsUserPlaced()
        "#,
        )
        .expect("user placed drag state query should succeed");
    let is_moving = app
        .env
        .borrow()
        .state()
        .borrow()
        .widgets
        .get_by_name("UserPlacedDragFrame")
        .map(|frame| frame.is_moving)
        .expect("user placed drag frame should exist");

    assert!(
        !is_moving,
        "StopMovingOrSizing should clear the moving state after drag stop"
    );
    assert!(
        user_placed,
        "StopMovingOrSizing should mark a dragged frame as user placed"
    );
}

#[test]
fn drag_start_requires_registered_button_match() {
    let mut app = build_test_app(ScreenKind::Game);

    {
        let env = app.env.borrow();
        env.exec(
            r#"
            __mismatched_drag_start_calls = 0
            MismatchedDragButtonFrame = CreateFrame("Frame", "MismatchedDragButtonFrame", UIParent)
            MismatchedDragButtonFrame:SetSize(100, 100)
            MismatchedDragButtonFrame:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 50, -50)
            MismatchedDragButtonFrame:EnableMouse(true)
            MismatchedDragButtonFrame:RegisterForDrag("RightButton")
            MismatchedDragButtonFrame:SetScript("OnDragStart", function()
                __mismatched_drag_start_calls = __mismatched_drag_start_calls + 1
            end)
            "#,
        )
        .expect("mismatched drag button frame setup should succeed");
    }

    rebuild_hittable_cache(&app);
    app.handle_mouse_move(Point::new(60.0, 60.0));
    app.handle_mouse_down(Point::new(60.0, 60.0));
    app.handle_mouse_move(Point::new(90.0, 90.0));

    let drag_start_calls: f64 = app
        .env
        .borrow()
        .eval("return __mismatched_drag_start_calls")
        .expect("drag start call count query should succeed");
    let active_drag_frame = app.env.borrow().state().borrow().active_drag_frame;

    assert_eq!(
        drag_start_calls, 0.0,
        "left-button drag should not fire OnDragStart when only RightButton is registered"
    );
    assert_eq!(
        active_drag_frame, None,
        "mismatched drag button should not activate a drag frame"
    );
}

#[test]
fn slider_reports_thumb_drag_state_while_mouse_is_held() {
    let mut app = build_test_app(ScreenKind::Game);

    {
        let env = app.env.borrow();
        env.exec(
            r#"
            SliderThumbDragFrame = CreateFrame("Slider", "SliderThumbDragFrame", UIParent)
            SliderThumbDragFrame:SetSize(120, 20)
            SliderThumbDragFrame:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
            SliderThumbDragFrame:EnableMouse(true)
            "#,
        )
        .expect("slider setup should succeed");
    }

    rebuild_hittable_cache(&app);
    let drag_pos = Point::new(150.0, 110.0);

    let before_mouse_down: bool = app
        .env
        .borrow()
        .eval("return SliderThumbDragFrame:IsDraggingThumb()")
        .expect("initial thumb drag query should succeed");
    assert!(
        !before_mouse_down,
        "fresh sliders should not report thumb dragging"
    );

    app.handle_mouse_move(drag_pos);
    app.handle_mouse_down(drag_pos);

    let during_mouse_down: bool = app
        .env
        .borrow()
        .eval("return SliderThumbDragFrame:IsDraggingThumb()")
        .expect("active thumb drag query should succeed");
    assert!(
        during_mouse_down,
        "slider should report thumb dragging while left mouse is held on it"
    );

    app.handle_mouse_up(drag_pos);

    let after_mouse_up: bool = app
        .env
        .borrow()
        .eval("return SliderThumbDragFrame:IsDraggingThumb()")
        .expect("post mouse up thumb drag query should succeed");
    assert!(
        !after_mouse_up,
        "slider thumb drag state should clear on mouse up"
    );
}

#[test]
fn vertical_slider_thumb_drag_scrolls_without_dragging_its_parent() {
    let mut app = build_test_app(ScreenKind::Game);
    app.env
        .borrow()
        .exec(
            r#"
        local parent = CreateFrame('Frame', 'SliderDragParent', UIParent)
        parent:SetSize(100, 120)
        parent:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 100, -100)
        parent:EnableMouse(true)
        parent:RegisterForDrag('LeftButton')
        ParentDragStarts = 0
        parent:SetScript('OnDragStart', function() ParentDragStarts = ParentDragStarts + 1 end)

        local scroll = CreateFrame('ScrollFrame', 'SliderDragScroll', parent)
        scroll:SetSize(80, 120)
        scroll:SetPoint('TOPLEFT')
        local content = CreateFrame('Frame', nil, scroll)
        content:SetSize(80, 320)
        scroll:SetScrollChild(content)

        local slider = CreateFrame('Slider', 'SliderDragBar', scroll)
        slider:SetSize(20, 120)
        slider:SetPoint('TOPLEFT', scroll, 'TOPRIGHT')
        slider:SetOrientation('VERTICAL')
        local thumb = slider:CreateTexture(nil, 'OVERLAY')
        thumb:SetSize(20, 20)
        slider:SetThumbTexture(thumb)
        slider:SetMinMaxValues(0, 200)
        SliderDragChanges = 0
        slider:SetScript('OnValueChanged', function(_, value, userInput)
            assert(userInput == true)
            SliderDragChanges = SliderDragChanges + 1
            scroll:SetVerticalScroll(value)
        end)
    "#,
        )
        .unwrap();
    rebuild_hittable_cache(&app);

    let press = Point::new(190.0, 115.0);
    app.handle_mouse_down(press);
    assert_eq!(
        app.env
            .borrow()
            .eval::<(f64, bool)>("return SliderDragBar:GetValue(), SliderDragBar:IsDraggingThumb()")
            .unwrap(),
        (0.0, true)
    );
    app.handle_mouse_move(Point::new(190.0, 165.0));
    assert_eq!(
        app.env
            .borrow()
            .eval::<(f64, f64)>(
                "return SliderDragBar:GetValue(), SliderDragScroll:GetVerticalScroll()"
            )
            .unwrap(),
        (100.0, 100.0)
    );
    let outside = Point::new(200.0, 300.0);
    app.handle_mouse_move(outside);
    app.handle_mouse_up(outside);
    app.handle_mouse_move(press);
    assert_eq!(
        app.env
            .borrow()
            .eval::<(f64, f64, bool, i32, i32)>(
                "return SliderDragBar:GetValue(), SliderDragScroll:GetVerticalScroll(),
                SliderDragBar:IsDraggingThumb(), SliderDragChanges, ParentDragStarts"
            )
            .unwrap(),
        (200.0, 200.0, false, 2, 0)
    );
}

#[test]
fn horizontal_slider_thumb_drag_respects_obey_step() {
    let mut app = build_test_app(ScreenKind::Game);
    app.env
        .borrow()
        .exec(
            r#"
        local slider = CreateFrame('Slider', 'SteppedDragSlider', UIParent)
        slider:SetSize(120, 20)
        slider:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 100, -100)
        slider:SetOrientation('HORIZONTAL')
        local thumb = slider:CreateTexture(nil, 'OVERLAY')
        thumb:SetSize(20, 20)
        slider:SetThumbTexture(thumb)
        slider:SetMinMaxValues(10, 110)
        slider:SetValueStep(25)
        slider:SetObeyStepOnDrag(true)
    "#,
        )
        .unwrap();
    rebuild_hittable_cache(&app);

    app.handle_mouse_down(Point::new(116.0, 110.0));
    let first_end = Point::new(151.0, 110.0);
    app.handle_mouse_move(first_end);
    app.handle_mouse_up(first_end);
    assert_eq!(
        app.env
            .borrow()
            .eval::<f64>("return SteppedDragSlider:GetValue()")
            .unwrap(),
        35.0
    );

    app.env
        .borrow()
        .exec("SteppedDragSlider:SetObeyStepOnDrag(false)")
        .unwrap();
    app.handle_mouse_down(Point::new(135.0, 110.0));
    app.handle_mouse_move(Point::new(145.0, 110.0));
    let value: f64 = app
        .env
        .borrow()
        .eval("return SteppedDragSlider:GetValue()")
        .unwrap();
    assert!((value - 45.0).abs() < 1e-5, "unexpected drag value {value}");
}

#[test]
fn pass_through_buttons_reroute_clicks_and_can_be_cleared() {
    let mut app = build_test_app(ScreenKind::Game);
    setup_pass_through_test_frames(&app);

    rebuild_hittable_cache(&app);
    let click_pos = Point::new(150.0, 150.0);

    app.handle_mouse_down(click_pos);
    app.handle_mouse_up(click_pos);
    app.handle_right_mouse_down(click_pos);
    app.handle_right_mouse_up(click_pos);

    let (parent_left, parent_right, child_left, child_right) = read_pass_through_counters(&app);
    assert_eq!(parent_left, 0.0, "left click should not pass through");
    assert_eq!(
        parent_right, 1.0,
        "right click should pass through to parent"
    );
    assert_eq!(
        child_left, 1.0,
        "child should still receive non-passthrough left clicks"
    );
    assert_eq!(
        child_right, 0.0,
        "child should not receive passthrough right clicks"
    );

    clear_pass_through_buttons(&app);
    rebuild_hittable_cache(&app);
    app.handle_right_mouse_down(click_pos);
    app.handle_right_mouse_up(click_pos);

    let (_, cleared_parent_right, _, cleared_child_right) = read_pass_through_counters(&app);
    assert_eq!(
        cleared_parent_right, 0.0,
        "clearing pass-through buttons should stop rerouting right clicks"
    );
    assert_eq!(
        cleared_child_right, 1.0,
        "child should receive right clicks again after passthrough is cleared"
    );
}

#[test]
fn hover_and_click_use_render_order_of_parent_and_overlapping_children() {
    let mut app = build_test_app(ScreenKind::Game);

    {
        let env = app.env.borrow();
        env.exec(
            r#"
            HitOrderParent = CreateFrame("Button", "HitOrderParent", UIParent)
            HitOrderParent:SetSize(100, 100)
            HitOrderParent:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
            HitOrderParent:SetFrameLevel(10)
            HitOrderParent:EnableMouse(true)

            HitOrderHigh = CreateFrame("Button", "HitOrderHigh", HitOrderParent)
            HitOrderHigh:SetAllPoints(HitOrderParent)
            HitOrderHigh:SetFrameLevel(12)
            HitOrderHigh:EnableMouse(true)
            HitOrderHigh:SetScript("OnClick", function()
                __hit_order_high_clicks = (__hit_order_high_clicks or 0) + 1
            end)

            HitOrderLow = CreateFrame("Button", "HitOrderLow", HitOrderParent)
            HitOrderLow:SetAllPoints(HitOrderParent)
            HitOrderLow:SetFrameLevel(11)
            HitOrderLow:EnableMouse(true)
            HitOrderLow:SetScript("OnClick", function()
                __hit_order_low_clicks = (__hit_order_low_clicks or 0) + 1
            end)

            __hit_order_high_clicks = 0
            __hit_order_low_clicks = 0
            "#,
        )
        .expect("hit-order test setup should succeed");
    }

    rebuild_hittable_cache(&app);
    let hover_pos = Point::new(150.0, 150.0);
    app.handle_mouse_move(hover_pos);

    let hovered_name = {
        let env = app.env.borrow();
        let state = env.state().borrow();
        let hovered_id = state.hovered_frame.expect("a child should be hovered");
        state
            .widgets
            .get(hovered_id)
            .and_then(|frame| frame.name.clone())
            .expect("hovered frame should have a name")
    };
    assert_eq!(
        hovered_name, "HitOrderHigh",
        "hover should resolve to the highest-rendered child, not the last-created child"
    );

    app.handle_mouse_down(hover_pos);
    app.handle_mouse_up(hover_pos);

    let (high_clicks, low_clicks): (f64, f64) = app
        .env
        .borrow()
        .eval("return __hit_order_high_clicks, __hit_order_low_clicks")
        .expect("click counters should be readable");
    assert_eq!(
        high_clicks, 1.0,
        "click should go to the highest-rendered child"
    );
    assert_eq!(
        low_clicks, 0.0,
        "lower-rendered sibling should not steal the click by creation order"
    );

    app.env
        .borrow()
        .exec("HitOrderHigh:SetFrameLevel(3) HitOrderLow:SetFrameLevel(1)")
        .expect("children below their parent");
    rebuild_hittable_cache(&app);
    app.handle_mouse_move(hover_pos);
    app.env
        .borrow()
        .exec("assert(GetMouseFoci()[1] == HitOrderParent)")
        .expect("a parent above its children takes the pointer");
}

#[test]
fn alpha_zero_mouse_enabled_frames_remain_clickable() {
    let mut app = build_test_app(ScreenKind::Game);

    {
        let env = app.env.borrow();
        env.exec(
            r#"
            AlphaZeroClickButton = CreateFrame("Button", "AlphaZeroClickButton", UIParent)
            AlphaZeroClickButton:SetSize(100, 100)
            AlphaZeroClickButton:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
            AlphaZeroClickButton:EnableMouse(true)
            AlphaZeroClickButton:SetAlpha(0)
            AlphaZeroClickButton:SetScript("OnClick", function()
                __alpha_zero_clicks = (__alpha_zero_clicks or 0) + 1
            end)
            __alpha_zero_clicks = 0
            "#,
        )
        .expect("alpha-zero click setup should succeed");
    }

    rebuild_hittable_cache(&app);
    let click_pos = Point::new(150.0, 150.0);
    app.handle_mouse_down(click_pos);
    app.handle_mouse_up(click_pos);

    let clicks: f64 = app
        .env
        .borrow()
        .eval("return __alpha_zero_clicks")
        .expect("alpha-zero click count should be readable");
    assert_eq!(
        clicks, 1.0,
        "alpha controls rendering, not mouse hit-test eligibility"
    );
}

#[test]
fn propagated_mouse_clicks_fire_parent_mouse_handlers() {
    let mut app = build_test_app(ScreenKind::Game);

    {
        let env = app.env.borrow();
        env.exec(
            r#"
            PropagatingDropdownParent = CreateFrame("Button", "PropagatingDropdownParent", UIParent)
            PropagatingDropdownParent:SetSize(100, 100)
            PropagatingDropdownParent:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
            PropagatingDropdownParent:SetScript("OnMouseDown", function(_, button)
                __propagated_parent_down = (__propagated_parent_down or "") .. button .. ";"
            end)

            PropagatingDropdownChild = CreateFrame("Button", "PropagatingDropdownChild", PropagatingDropdownParent)
            PropagatingDropdownChild:SetAllPoints(PropagatingDropdownParent)
            PropagatingDropdownChild:SetPropagateMouseClicks(true)
            PropagatingDropdownChild:SetScript("OnMouseDown", function(_, button)
                __propagated_child_down = (__propagated_child_down or "") .. button .. ";"
            end)

            __propagated_parent_down = ""
            __propagated_child_down = ""
            "#,
        )
        .expect("propagating click setup should succeed");
    }

    rebuild_hittable_cache(&app);
    app.handle_mouse_down(Point::new(150.0, 150.0));

    let (parent_down, child_down): (String, String) = app
        .env
        .borrow()
        .eval("return __propagated_parent_down, __propagated_child_down")
        .expect("propagated click counters should be readable");
    assert_eq!(child_down, "LeftButton;");
    assert_eq!(parent_down, "LeftButton;");
}

/// A press raises the window of the pressed frame before `OnMouseDown`, above a window with a
/// higher level (clean-room 204 and 208).
#[test]
fn a_press_brings_the_lower_of_two_overlapping_windows_to_the_front() {
    let mut app = build_test_app(ScreenKind::Game);
    app.env
        .borrow()
        .exec(
            r#"
            local function window(name, x, level)
                local frame = CreateFrame("Frame", name, UIParent)
                frame:SetToplevel(true)
                frame:SetFrameLevel(level)
                frame:SetSize(100, 100)
                frame:SetPoint("TOPLEFT", UIParent, "TOPLEFT", x, -100)
                frame:EnableMouse(true)
                return frame
            end
            local lower = window("PressLower", 100, 1)
            local upper = window("PressUpper", 150, 20)
            lower:SetScript("OnMouseDown", function(self)
                PressSawRaise = self:GetRaisedFrameLevel() > upper:GetRaisedFrameLevel()
            end)
            "#,
        )
        .expect("two overlapping windows");
    rebuild_hittable_cache(&app);
    let overlap = Point::new(175.0, 150.0);
    app.handle_mouse_move(overlap);
    assert_eq!(hovered_name(&app).as_deref(), Some("PressUpper"));

    let free_part = Point::new(125.0, 150.0);
    app.handle_mouse_down(free_part);
    app.handle_mouse_up(free_part);
    app.handle_mouse_move(overlap);

    assert_eq!(hovered_name(&app).as_deref(), Some("PressLower"));
    let saw_raise: bool = app.env.borrow().eval("return PressSawRaise").unwrap();
    assert!(saw_raise, "the raise comes before OnMouseDown");
}

/// A toplevel button `PressPanel` that records its raise and its `OnMouseDown`.
fn app_with_press_panel(setup: &str) -> App {
    let app = build_test_app(ScreenKind::Game);
    let script = format!(
        r#"
        local panel = CreateFrame("Button", "PressPanel", UIParent)
        panel:SetToplevel(true)
        panel:SetSize(100, 100)
        panel:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
        PressDowns = 0
        panel:SetScript("OnMouseDown", function() PressDowns = PressDowns + 1 end)
        {setup}
        "#
    );
    app.env.borrow().exec(&script).expect("press panel");
    rebuild_hittable_cache(&app);
    app
}

fn press_panel_state(app: &App) -> (u32, u32) {
    let env = app.env.borrow();
    env.eval("return PressPanel:GetRaisedFrameLevel(), PressDowns")
        .expect("press panel state")
}

/// Clean-room answer 395, section 4: the drag blocks the raise and `OnMouseDown`.
#[test]
fn a_press_on_the_dragged_frame_does_not_raise_it() {
    let mut app = app_with_press_panel(
        r#"
        panel:RegisterForDrag("LeftButton")
        panel:SetScript("OnDragStart", function() end)
        CreateFrame("Frame", "PressOther", UIParent):SetToplevel(true)
        "#,
    );
    let start = Point::new(150.0, 150.0);
    let dragged = Point::new(170.0, 170.0);
    app.handle_mouse_move(start);
    app.handle_mouse_down(start);
    app.handle_mouse_move(dragged);
    app.env.borrow().exec("PressOther:Raise()").unwrap();
    let before = press_panel_state(&app);
    assert_eq!(before.1, 1, "the left press before the drag");

    app.handle_right_mouse_down(dragged);
    assert_eq!(press_panel_state(&app), before);

    app.handle_right_mouse_up(dragged);
    app.handle_mouse_up(dragged);
    app.handle_right_mouse_down(dragged);
    let (raised, downs) = press_panel_state(&app);
    assert!(raised > before.0, "the drag has ended");
    assert_eq!(downs, 2);
}

/// The button mask of `RegisterForMouse` comes before the raise (answer 395, section 4).
#[test]
fn a_button_outside_the_mouse_mask_does_not_raise() {
    let mut app = app_with_press_panel(r#"panel:RegisterForMouse("LeftButtonDown")"#);
    let inside = Point::new(150.0, 150.0);

    app.handle_right_mouse_down(inside);
    app.handle_right_mouse_up(inside);
    assert_eq!(press_panel_state(&app), (0, 0));

    app.handle_mouse_down(inside);
    let (raised, downs) = press_panel_state(&app);
    assert!(raised > 0 && downs == 1);
}

/// Each frame that a mouse down reaches does its own raise (answer 395, section 4).
#[test]
fn a_propagated_press_raises_each_toplevel_frame() {
    let mut app = app_with_press_panel(
        r#"
        local child = CreateFrame("Button", "PressChild", panel)
        child:SetAllPoints()
        child:SetToplevel(true)
        child:SetPropagateMouseClicks(true)
        "#,
    );
    app.handle_mouse_down(Point::new(150.0, 150.0));

    let (raised, downs) = press_panel_state(&app);
    assert!(raised > 0, "the parent raises too");
    assert_eq!(downs, 1);
}

fn hovered_name(app: &App) -> Option<String> {
    let env = app.env.borrow();
    let state = env.state().borrow();
    let hovered = state.widgets.get(state.hovered_frame?)?;
    hovered.name.clone()
}

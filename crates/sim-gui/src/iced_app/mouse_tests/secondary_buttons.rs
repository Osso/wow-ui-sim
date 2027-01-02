//! The middle button, the buttons 4 and 5 and the wheel, from the event of the window to the
//! scripts.

use super::*;
use crate::iced_app::render::mouse_events::handle_mouse_event;
use iced::{Rectangle, Size, mouse};

const INSIDE: Point = Point::new(150.0, 150.0);
const BUTTONS: [(mouse::Button, &str); 3] = [
    (mouse::Button::Middle, "MiddleButton"),
    (mouse::Button::Back, "Button4"),
    (mouse::Button::Forward, "Button5"),
];

/// Sends a window event to the app, as the canvas does.
fn send(app: &mut App, event: mouse::Event, at: Point) {
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(1024.0, 768.0));
    let action = handle_mouse_event(&event, bounds, mouse::Cursor::Available(at), None);
    let message = action.expect("the canvas takes the button").into_inner().0;
    let _ = app.update(message.expect("a message"));
}

fn click(app: &mut App, button: mouse::Button) {
    send(app, mouse::Event::ButtonPressed(button), INSIDE);
    send(app, mouse::Event::ButtonReleased(button), INSIDE);
}

/// A toplevel button that logs its scripts in `Log`.
fn app_with_log(setup: &str) -> App {
    let app = app_with_press_panel(&format!(
        r#"
        Log = ""
        for _, script in ipairs({{ "OnMouseDown", "OnClick", "OnMouseUp" }}) do
            panel:SetScript(script, function(_, button)
                Log = Log .. script .. ":" .. button .. ":" .. tostring(IsMouseButtonDown(button)) .. ";"
            end)
        end
        {setup}
        "#
    ));
    app
}

fn take_log(app: &App) -> String {
    let env = app.env.borrow();
    env.eval("local log = Log; Log = \"\"; return log").unwrap()
}

#[test]
fn the_other_buttons_press_and_click_the_frame() {
    for (button, name) in BUTTONS {
        let mut app = app_with_log(r#"panel:RegisterForClicks("AnyUp")"#);
        click(&mut app, button);
        let log = take_log(&app);
        assert_eq!(
            log,
            format!("OnMouseDown:{name}:true;OnClick:{name}:false;OnMouseUp:{name}:false;")
        );
        assert!(press_panel_state(&app).0 > 0, "{name} raises the window");
        assert!(!app.inspector_visible);
    }
}

#[test]
fn the_click_of_the_other_buttons_needs_a_registration() {
    for (button, name) in BUTTONS {
        let mut app = app_with_log("");
        click(&mut app, button);
        assert!(!take_log(&app).contains("OnClick"), "{name}");

        let register = format!(r#"PressPanel:RegisterForClicks("{name}Down")"#);
        app.env.borrow().exec(&register).unwrap();
        click(&mut app, button);
        let log = take_log(&app);
        assert!(log.contains(&format!("OnClick:{name}:true;")), "{log}");
        assert_eq!(log.matches("OnClick").count(), 1, "{log}");
    }
}

#[test]
fn a_release_outside_ends_the_press_without_a_click() {
    for (button, name) in BUTTONS {
        let mut app = app_with_log(r#"panel:RegisterForClicks("AnyUp")"#);
        send(&mut app, mouse::Event::ButtonPressed(button), INSIDE);
        let outside = Point::new(-5.0, 150.0);
        send(&mut app, mouse::Event::ButtonReleased(button), outside);
        let log = take_log(&app);
        assert_eq!(
            log,
            format!("OnMouseDown:{name}:true;OnMouseUp:{name}:false;")
        );
    }
}

#[test]
fn control_shift_middle_click_opens_the_inspector_only() {
    let mut app = app_with_log(r#"panel:RegisterForClicks("AnyUp", "AnyDown")"#);
    let _ = app.update(Message::ModifiersChanged(iced::keyboard::Modifiers::CTRL));
    click(&mut app, mouse::Button::Middle);
    assert!(!app.inspector_visible, "Ctrl alone is a click");
    assert!(take_log(&app).contains("OnClick:MiddleButton"));

    let both = iced::keyboard::Modifiers::CTRL | iced::keyboard::Modifiers::SHIFT;
    let _ = app.update(Message::ModifiersChanged(both));
    click(&mut app, mouse::Button::Middle);
    assert!(app.inspector_visible);
    assert_eq!(take_log(&app), "");
}

/// Two frames beside each other. The left one takes a drag of `buttons`.
fn app_with_drag_frames(buttons: &str) -> App {
    let app = build_test_app(ScreenKind::Game);
    let script = format!(
        r#"
        Log = ""
        for index, name in ipairs({{ "DragFrom", "DragTo" }}) do
            local frame = CreateFrame("Button", name, UIParent)
            frame:SetSize(100, 100)
            frame:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100 * index, -100)
            frame:RegisterForClicks("AnyUp")
            for _, script in ipairs({{ "OnDragStart", "OnDragStop", "OnReceiveDrag", "OnClick" }}) do
                frame:SetScript(script, function(_, button)
                    Log = Log .. name .. ":" .. script .. ":" .. tostring(button) .. ";"
                end)
            end
        end
        DragFrom:RegisterForDrag({buttons})
        "#
    );
    app.env.borrow().exec(&script).unwrap();
    rebuild_hittable_cache(&app);
    app
}

fn drag_to(app: &mut App, button: mouse::Button, end: Point) {
    send(app, mouse::Event::ButtonPressed(button), INSIDE);
    app.handle_mouse_move(Point::new(170.0, 150.0));
    app.handle_mouse_move(end);
    send(app, mouse::Event::ButtonReleased(button), end);
}

const OTHER_FRAME: Point = Point::new(250.0, 150.0);

#[test]
fn a_registered_button_drags_from_one_frame_to_another() {
    for (button, name) in BUTTONS
        .into_iter()
        .chain([(mouse::Button::Right, "RightButton")])
    {
        let mut app = app_with_drag_frames(&format!("\"{name}\""));
        drag_to(&mut app, button, OTHER_FRAME);
        assert_eq!(
            take_log(&app),
            format!(
                "DragFrom:OnDragStart:{name};DragFrom:OnDragStop:{name};DragTo:OnReceiveDrag:{name};"
            )
        );
        // The release on the source frame ends the drag and clicks nothing.
        drag_to(&mut app, button, INSIDE);
        assert!(!take_log(&app).contains("OnClick"), "{name}");
        click(&mut app, button);
        assert_eq!(take_log(&app), format!("DragFrom:OnClick:{name};"));
    }
}

#[test]
fn a_button_without_a_drag_registration_still_clicks() {
    for (button, name) in BUTTONS
        .into_iter()
        .chain([(mouse::Button::Right, "RightButton")])
    {
        let mut app = app_with_drag_frames("\"LeftButton\"");
        drag_to(&mut app, button, INSIDE);
        assert_eq!(take_log(&app), format!("DragFrom:OnClick:{name};"));
    }
}

/// A right drag keeps what it picked up for the frame under the release; a right click
/// without a drag drops it.
#[test]
fn only_a_right_release_without_a_drag_clears_the_cursor() {
    for (registered, kept) in [("\"RightButton\"", true), ("\"LeftButton\"", false)] {
        let mut app = app_with_drag_frames(registered);
        app.env.borrow().state().borrow_mut().cursor_item =
            Some(wow_ui_sim::lua_api::state::CursorInfo::Spell { spell_id: 19750 });
        drag_to(&mut app, mouse::Button::Right, OTHER_FRAME);
        let holds = app.env.borrow().state().borrow().cursor_item.is_some();
        assert_eq!(holds, kept, "drag registered for {registered}");
    }
}

/// One drag at a time: the other button neither ends nor replaces it.
#[test]
fn another_button_does_not_end_a_drag() {
    let mut app = app_with_drag_frames(r#""LeftButton", "RightButton""#);
    send(
        &mut app,
        mouse::Event::ButtonPressed(mouse::Button::Right),
        INSIDE,
    );
    app.handle_mouse_move(Point::new(170.0, 150.0));
    click(&mut app, mouse::Button::Left);
    assert_eq!(app.drag_button, Some("RightButton"));
    send(
        &mut app,
        mouse::Event::ButtonReleased(mouse::Button::Right),
        OTHER_FRAME,
    );
    let log = take_log(&app);
    assert!(
        log.ends_with("DragFrom:OnDragStop:RightButton;DragTo:OnReceiveDrag:RightButton;"),
        "{log}"
    );
    assert_eq!(log.matches("OnDragStart").count(), 1, "{log}");
}

const WORLD: Point = Point::new(600.0, 600.0);

/// A frame at `INSIDE`, and buttons that bindings click.
fn app_with_bindings() -> App {
    let app = app_with_log("");
    app.env
        .borrow()
        .exec(
            r#"
            for _, name in ipairs({ "Plain", "Shifted" }) do
                local target = CreateFrame("Button", name .. "Target", UIParent)
                target:RegisterForClicks("AnyDown", "AnyUp")
                target:SetScript("OnClick", function(_, button, down)
                    Log = Log .. name .. ":" .. button .. ":" .. tostring(down) .. ";"
                end)
            end
            for index = 3, 5 do
                assert(SetBindingClick("BUTTON" .. index, "PlainTarget", "B" .. index))
                assert(SetBindingClick("SHIFT-BUTTON" .. index, "ShiftedTarget", "B" .. index))
            end
            "#,
        )
        .unwrap();
    app
}

#[test]
fn a_press_on_the_world_runs_the_binding_of_the_button() {
    for (index, (button, _)) in BUTTONS.into_iter().enumerate() {
        let name = format!("B{}", index + 3);
        for (keys, target) in [
            (iced::keyboard::Modifiers::empty(), "Plain"),
            (iced::keyboard::Modifiers::SHIFT, "Shifted"),
        ] {
            let mut app = app_with_bindings();
            let _ = app.update(Message::ModifiersChanged(keys));
            send(&mut app, mouse::Event::ButtonPressed(button), WORLD);
            assert_eq!(take_log(&app), format!("{target}:{name}:true;"));
            // The release belongs to the binding, also over a frame.
            send(&mut app, mouse::Event::ButtonReleased(button), INSIDE);
            assert_eq!(take_log(&app), format!("{target}:{name}:false;"));
        }
    }
}

#[test]
fn a_press_on_a_frame_runs_no_binding() {
    for (button, name) in BUTTONS {
        let mut app = app_with_bindings();
        send(&mut app, mouse::Event::ButtonPressed(button), INSIDE);
        send(&mut app, mouse::Event::ButtonReleased(button), WORLD);
        assert_eq!(
            take_log(&app),
            format!("OnMouseDown:{name}:true;OnMouseUp:{name}:false;")
        );
    }
}

#[test]
fn a_release_outside_the_window_ends_the_binding() {
    let mut app = app_with_bindings();
    send(
        &mut app,
        mouse::Event::ButtonPressed(mouse::Button::Middle),
        WORLD,
    );
    let outside = Point::new(-5.0, 150.0);
    send(
        &mut app,
        mouse::Event::ButtonReleased(mouse::Button::Middle),
        outside,
    );
    assert_eq!(take_log(&app), "Plain:B3:true;Plain:B3:false;");
}

fn scroll(app: &mut App, lines: f32, at: Point) {
    app.handle_mouse_move(at);
    let delta = mouse::ScrollDelta::Lines { x: 0.0, y: lines };
    send(app, mouse::Event::WheelScrolled { delta }, at);
}

#[test]
fn the_wheel_runs_its_binding_when_no_frame_takes_it() {
    let mut app = app_with_bindings();
    app.env
        .borrow()
        .exec(
            r#"
            assert(SetBindingClick("MOUSEWHEELUP", "PlainTarget", "Up"))
            assert(SetBindingClick("MOUSEWHEELDOWN", "PlainTarget", "Down"))
            assert(SetBindingClick("SHIFT-MOUSEWHEELUP", "ShiftedTarget", "Up"))
            "#,
        )
        .unwrap();
    scroll(&mut app, 1.0, WORLD);
    assert_eq!(take_log(&app), "Plain:Up:true;Plain:Up:false;");
    // `PressPanel` takes clicks, but no wheel.
    scroll(&mut app, -1.0, INSIDE);
    assert_eq!(take_log(&app), "Plain:Down:true;Plain:Down:false;");

    let _ = app.update(Message::ModifiersChanged(iced::keyboard::Modifiers::SHIFT));
    scroll(&mut app, 1.0, WORLD);
    assert_eq!(take_log(&app), "Shifted:Up:true;Shifted:Up:false;");

    app.env
        .borrow()
        .exec(r#"PressPanel:SetScript("OnMouseWheel", function(_, delta) Log = Log .. delta end)"#)
        .unwrap();
    rebuild_hittable_cache(&app);
    scroll(&mut app, 1.0, INSIDE);
    assert_eq!(take_log(&app), "1");
}

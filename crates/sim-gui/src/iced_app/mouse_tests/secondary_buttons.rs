//! The middle button and the buttons 4 and 5, from the event of the window to the scripts.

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

//! `CLICK <button>:<mouseButton>` bindings: a bound key clicks the named button.
//!
//! See `docs/specs/click-binding-dispatch.md`.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env_with_button(kind: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.exec(&format!(
        r#"
        clicks = {{}}
        local button = CreateFrame("{kind}", "BoundButton", UIParent)
        for _, script in ipairs({{ "PreClick", "OnClick", "PostClick" }}) do
            button:SetScript(script, function(self, name, down)
                table.insert(clicks, script .. ":" .. name .. ":" .. tostring(down))
            end)
        end
        "#
    ))
    .expect("create the bound button");
    env
}

fn take_clicks(env: &WowLuaEnv) -> String {
    env.eval("local seen = table.concat(clicks, ','); clicks = {}; return seen")
        .expect("read click log")
}

fn click_of(mouse_button: &str, down: bool) -> String {
    ["PreClick", "OnClick", "PostClick"]
        .map(|script| format!("{script}:{mouse_button}:{down}"))
        .join(",")
}

/// Press and release `F9`, and return the clicks of each edge.
fn press_and_release(env: &WowLuaEnv) -> (String, String) {
    env.send_key_down("F9", None).expect("key down");
    let pressed = take_clicks(env);
    env.send_key_up("F9");
    (pressed, take_clicks(env))
}

fn none() -> String {
    String::new()
}

#[test]
fn unregistered_button_clicks_on_key_release() {
    let env = env_with_button("Button");
    env.exec("SetBindingClick('F9', 'BoundButton')").unwrap();

    assert_eq!(
        press_and_release(&env),
        (none(), click_of("LeftButton", false))
    );
}

#[test]
fn registered_edges_select_key_down_and_key_up() {
    let env = env_with_button("Button");
    env.exec("SetBindingClick('F9', 'BoundButton')").unwrap();

    env.exec("BoundButton:RegisterForClicks('AnyUp', 'LeftButtonDown')")
        .unwrap();
    assert_eq!(
        press_and_release(&env),
        (click_of("LeftButton", true), click_of("LeftButton", false))
    );

    env.exec("BoundButton:RegisterForClicks('AnyDown')")
        .unwrap();
    assert_eq!(
        press_and_release(&env),
        (click_of("LeftButton", true), none())
    );
}

/// The registration selects the edge, not the mouse button.
#[test]
fn a_click_binding_needs_only_a_registration_for_the_edge() {
    let env = env_with_button("Button");
    env.exec("SetBindingClick('F9', 'BoundButton', 'RightButton')")
        .unwrap();
    assert_eq!(
        press_and_release(&env),
        (none(), click_of("RightButton", false))
    );

    env.exec("BoundButton:RegisterForClicks('MiddleButtonDown')")
        .unwrap();
    assert_eq!(
        press_and_release(&env),
        (click_of("RightButton", true), none())
    );
}

#[test]
fn every_click_binding_setter_passes_its_mouse_button() {
    let setters = [
        "SetBinding('F9', 'CLICK BoundButton:MyKey')",
        "SetBindingClick('F9', 'BoundButton', 'MyKey')",
        "SetOverrideBindingClick(UIParent, false, 'F9', 'BoundButton', 'MyKey')",
        "SetOverrideBinding(UIParent, false, 'F9', 'CLICK BoundButton:MyKey')",
    ];
    for setter in setters {
        let env = env_with_button("Button");
        env.exec("BoundButton:RegisterForClicks('AnyUp')").unwrap();
        env.exec(setter).unwrap();

        assert_eq!(
            press_and_release(&env),
            (none(), click_of("MyKey", false)),
            "{setter}"
        );
    }
}

#[test]
fn hidden_button_clicks_and_disabled_button_does_not() {
    let env = env_with_button("CheckButton");
    env.exec("SetBindingClick('F9', 'BoundButton'); BoundButton:Hide()")
        .unwrap();

    assert_eq!(
        press_and_release(&env),
        (none(), click_of("LeftButton", false))
    );
    let checked: bool = env.eval("return BoundButton:GetChecked()").unwrap();
    assert!(checked, "a key click toggles a CheckButton");

    env.exec("BoundButton:Disable()").unwrap();
    assert_eq!(press_and_release(&env), (none(), none()));
    let checked: bool = env.eval("return BoundButton:GetChecked()").unwrap();
    assert!(checked, "a disabled CheckButton does not toggle");
}

/// The release does not reuse the target of the press (clean-room answer 173).
#[test]
fn release_looks_the_binding_of_the_press_up_again() {
    let env = env_with_button("Button");
    env.exec("SetBindingClick('F9', 'BoundButton')").unwrap();

    env.send_key_down("F9", None).unwrap();
    env.exec("SetBinding('F9')").unwrap();
    env.send_key_up("F9");
    assert_eq!(take_clicks(&env), "");

    env.exec("SetBindingClick('F9', 'BoundButton')").unwrap();
    env.send_key_down("F9", None).unwrap();
    env.exec("SetBindingClick('F9', 'BoundButton', 'RightButton')")
        .unwrap();
    env.send_key_up("F9");
    assert_eq!(take_clicks(&env), click_of("RightButton", false));
}

#[test]
fn focused_editbox_keeps_the_key_from_a_click_binding() {
    let env = env_with_button("Button");
    env.exec(
        r#"
        SetBindingClick('F9', 'BoundButton')
        CreateFrame("EditBox", "TypingBox", UIParent):SetFocus()
        "#,
    )
    .unwrap();

    assert_eq!(press_and_release(&env), (none(), none()));
}

/// A keyboard frame that records the keys which reach `OnKeyDown`.
fn listen_for_keys(env: &WowLuaEnv) {
    env.exec(
        r#"
        keys = {}
        local listener = CreateFrame("Frame", "KeyListener", UIParent)
        listener:EnableKeyboard(true)
        listener:SetScript("OnKeyDown", function(_, key) table.insert(keys, key) end)
        "#,
    )
    .expect("create the listener");
}

fn keys_seen(env: &WowLuaEnv) -> String {
    env.send_key_press("F9", None).expect("press F9");
    env.eval("local seen = table.concat(keys, ','); keys = {}; return seen")
        .expect("read key log")
}

/// A keyboard frame gets the key before the binding (clean-room answer 170),
/// so it propagates here. This test expected the click to keep the key from it.
#[test]
fn a_binding_without_a_button_to_click_clicks_nothing() {
    let env = env_with_button("Button");
    listen_for_keys(&env);
    env.exec("KeyListener:SetPropagateKeyboardInput(true)")
        .unwrap();
    for setter in [
        "SetBinding('F9', 'CLICK NoSuchButton:LeftButton')",
        "SetBindingClick('F9', 'KeyListener')",
        "assert(SetBinding('F9', 'CLICK BoundButton'))",
    ] {
        env.exec(setter).unwrap();

        assert_eq!(keys_seen(&env), "F9", "{setter}");
        assert_eq!(take_clicks(&env), "", "{setter}");
    }

    env.exec("SetBindingClick('F9', 'BoundButton')").unwrap();
    assert_eq!(keys_seen(&env), "F9");
    assert_ne!(take_clicks(&env), "", "the binding comes after the frame");
    let action: String = env.eval("return GetBindingAction('F9')").unwrap();
    assert_eq!(action, "CLICK BoundButton:LeftButton");
}

#[test]
fn a_missing_override_target_does_not_try_the_binding_below() {
    let env = env_with_button("Button");
    listen_for_keys(&env);
    env.exec(
        r#"
        SetBindingClick('F9', 'BoundButton')
        SetOverrideBindingClick(UIParent, false, 'F9', 'NoSuchButton')
        KeyListener:SetPropagateKeyboardInput(true)
        "#,
    )
    .unwrap();

    assert_eq!(keys_seen(&env), "F9");
    assert_eq!(take_clicks(&env), "");
}

#[test]
fn a_repeat_of_a_held_key_runs_no_binding() {
    let env = env_with_button("Button");
    env.exec(
        r#"
        BoundButton:RegisterForClicks('AnyDown')
        SetBindingClick('F9', 'BoundButton')
        SetBindingClick('ESCAPE', 'BoundButton')
        "#,
    )
    .unwrap();
    for key in ["F9", "ESCAPE", "F1"] {
        env.send_key_down(key, None).unwrap();
        env.exec("clicks = {}; ClearTarget()").unwrap();

        env.send_key_repeat(key, None).unwrap();
        env.send_key_up(key);

        assert_eq!(take_clicks(&env), "", "{key}");
        let targeted: bool = env.eval("return UnitExists('target')").unwrap();
        assert!(!targeted, "the normal binding of {key} must not run again");
    }
}

#[test]
fn a_repeat_still_types_and_moves_the_cursor_in_an_edit_box() {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.exec("CreateFrame('EditBox', 'TypingBox', UIParent):SetFocus()")
        .unwrap();

    env.send_key_down("A", Some("a")).unwrap();
    env.send_key_repeat("A", Some("a")).unwrap();
    env.send_key_repeat("LEFT", None).unwrap();

    let typed: (String, i32) = env
        .eval("return TypingBox:GetText(), TypingBox:GetCursorPosition()")
        .unwrap();
    assert_eq!(typed, ("aa".to_string(), 1));
}

/// `Click()` differs from a key binding: it toggles before the enabled check.
#[test]
fn click_on_a_disabled_checkbutton_toggles_it_without_on_click() {
    let env = env_with_button("CheckButton");
    env.exec("BoundButton:Disable(); BoundButton:Click()")
        .unwrap();

    let checked: bool = env.eval("return BoundButton:GetChecked()").unwrap();
    assert!(checked);
    assert_eq!(take_clicks(&env), "");
}

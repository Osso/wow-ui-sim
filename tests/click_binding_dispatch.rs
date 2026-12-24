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

#[test]
fn release_clicks_the_target_of_the_press() {
    let env = env_with_button("Button");
    env.exec("SetBindingClick('F9', 'BoundButton')").unwrap();

    env.send_key_down("F9", None).unwrap();
    env.exec("SetBinding('F9')").unwrap();
    env.send_key_up("F9");

    assert_eq!(take_clicks(&env), click_of("LeftButton", false));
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

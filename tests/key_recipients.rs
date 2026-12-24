//! Who gets a key press: `docs/specs/key-recipients.md`.

use wow_ui_sim::lua_api::WowLuaEnv;

/// F9 clicks `BoundButton` on both edges. `Listen` makes a keyboard frame.
fn env_with_bound_key() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.exec(
        r#"
        log = {}
        local button = CreateFrame("Button", "BoundButton", UIParent)
        button:RegisterForClicks("AnyDown", "AnyUp")
        button:SetScript("OnClick", function(_, _, down)
            table.insert(log, down and "bind:down" or "bind:up")
        end)
        SetBindingClick("F9", "BoundButton")
        SetBindingClick("ESCAPE", "BoundButton")

        function Listen(name, strata)
            local frame = CreateFrame("Frame", name, UIParent)
            frame:SetFrameStrata(strata or "MEDIUM")
            frame:EnableKeyboard(true)
            frame:SetScript("OnKeyDown", function() table.insert(log, name .. ":down") end)
            frame:SetScript("OnKeyUp", function() table.insert(log, name .. ":up") end)
            return frame
        end
        "#,
    )
    .expect("create the bound button");
    env
}

/// A focused EditBox that logs its key scripts.
fn env_with_focused_editbox() -> WowLuaEnv {
    let env = env_with_bound_key();
    env.exec(
        r#"
        box = CreateFrame("EditBox", nil, UIParent)
        box:SetScript("OnKeyDown", function() table.insert(log, "box:down") end)
        box:SetScript("OnEscapePressed", function() table.insert(log, "box:escape") end)
        box:SetScript("OnKeyUp", function() table.insert(log, "box:up") end)
        box:SetFocus()
        "#,
    )
    .expect("create the edit box");
    env
}

fn take_log(env: &WowLuaEnv) -> String {
    env.eval("local seen = table.concat(log, ','); log = {}; return seen")
        .expect("read the log")
}

fn press(env: &WowLuaEnv, key: &str) -> String {
    env.send_key_press(key, None).expect("press the key");
    take_log(env)
}

#[test]
fn a_consuming_frame_takes_a_bound_key_and_its_release() {
    let env = env_with_bound_key();
    env.exec("Listen('A')").unwrap();

    assert_eq!(press(&env, "F9"), "A:down,A:up");
}

#[test]
fn a_propagating_frame_lets_the_binding_run_and_gets_no_release() {
    let env = env_with_bound_key();
    env.exec("Listen('A'):SetPropagateKeyboardInput(true)")
        .unwrap();

    assert_eq!(press(&env, "F9"), "A:down,bind:down,bind:up");
}

#[test]
fn propagation_is_read_after_on_key_down() {
    let env = env_with_bound_key();
    env.exec(
        r#"
        frame = Listen("A")
        frame:SetScript("OnKeyDown", function(self) self:SetPropagateKeyboardInput(true) end)
        "#,
    )
    .unwrap();
    assert_eq!(press(&env, "F9"), "bind:down,bind:up");

    env.exec(
        "frame:SetScript('OnKeyDown', function(self) self:SetPropagateKeyboardInput(false) end)",
    )
    .unwrap();
    assert_eq!(press(&env, "F9"), "A:up");
}

#[test]
fn a_script_that_returns_true_lets_the_key_go_on() {
    let env = env_with_bound_key();
    env.exec("Listen('A'):SetScript('OnKeyDown', function() return true end)")
        .unwrap();

    assert_eq!(press(&env, "F9"), "bind:down,bind:up");
}

#[test]
fn a_frame_with_only_on_key_up_takes_the_press() {
    let env = env_with_bound_key();
    env.exec("Listen('A'):SetScript('OnKeyDown', nil)").unwrap();

    assert_eq!(press(&env, "F9"), "A:up");
}

#[test]
fn a_frame_needs_the_keyboard_a_key_script_and_visibility() {
    let env = env_with_bound_key();
    env.exec(
        r#"
        local scriptless = Listen("A")
        scriptless:SetScript("OnKeyDown", nil)
        scriptless:SetScript("OnKeyUp", nil)
        Listen("B"):EnableKeyboard(false)
        Listen("C"):Hide()
        "#,
    )
    .unwrap();

    assert_eq!(press(&env, "F9"), "bind:down,bind:up");
}

#[test]
fn recipients_go_by_strata_then_level_until_one_takes_the_key() {
    let env = env_with_bound_key();
    env.exec(
        r#"
        Listen("High", "HIGH"):SetPropagateKeyboardInput(true)
        Listen("Low", "LOW")
        local upper = Listen("Upper")
        upper:SetFrameLevel(20)
        upper:SetPropagateKeyboardInput(true)
        Listen("Lower"):SetFrameLevel(10)
        "#,
    )
    .unwrap();

    assert_eq!(
        press(&env, "F9"),
        "High:down,Upper:down,Lower:down,Lower:up"
    );
}

#[test]
fn the_release_goes_to_the_saved_frame_after_it_hides() {
    let env = env_with_bound_key();
    env.exec("Listen('A'):SetScript('OnKeyDown', function(self) self:Hide() end)")
        .unwrap();

    assert_eq!(press(&env, "F9"), "A:up");
}

#[test]
fn a_focused_editbox_takes_escape_after_its_on_key_down() {
    let env = env_with_focused_editbox();

    assert_eq!(press(&env, "ESCAPE"), "box:down,box:escape,box:up");
}

#[test]
fn a_propagating_editbox_forwards_escape_without_its_handler() {
    let env = env_with_focused_editbox();
    env.exec("box:SetPropagateKeyboardInput(true)").unwrap();

    assert_eq!(press(&env, "ESCAPE"), "box:down,bind:down,bind:up");
}

/// The character is a separate event. INFERRED: it goes to the focused EditBox
/// although a higher frame took the key.
#[test]
fn a_higher_frame_takes_the_key_before_the_focused_editbox() {
    let env = env_with_focused_editbox();
    env.exec("Listen('A', 'HIGH')").unwrap();

    env.send_key_press("X", Some("x")).expect("press X");

    assert_eq!(take_log(&env), "A:down,A:up");
    let text: String = env.eval("return box:GetText()").unwrap();
    assert_eq!(text, "x");
}

/// The frame `A` logs each script with its key, CTRL and SHIFT.
fn env_with_recorder() -> WowLuaEnv {
    let env = env_with_bound_key();
    env.exec(
        r#"
        frame = Listen("A")
        for _, script in ipairs({ "OnKeyDown", "OnKeyUp" }) do
            frame:SetScript(script, function(_, key)
                local control, shift = tostring(IsControlKeyDown()), tostring(IsShiftKeyDown())
                table.insert(log, strjoin(":", script, key, control, shift))
            end)
        end
        "#,
    )
    .expect("create the recording frame");
    env
}

#[test]
fn a_script_gets_the_key_alone_and_reads_the_modifiers() {
    let env = env_with_recorder();
    env.send_key_down("CTRL-A", None).unwrap();
    assert_eq!(take_log(&env), "OnKeyDown:A:true:false");

    // CTRL is up before A: the release carries the key alone.
    env.send_key_up("A");
    assert_eq!(take_log(&env), "OnKeyUp:A:false:false");
}

#[test]
fn a_modifier_key_is_a_key_of_its_own() {
    let env = env_with_bound_key();
    env.exec(
        r#"
        local frame = Listen("A")
        frame:SetScript("OnKeyDown", function(_, key) table.insert(log, "down:" .. key) end)
        frame:SetScript("OnKeyUp", function(_, key) table.insert(log, "up:" .. key) end)
        "#,
    )
    .unwrap();
    for key in ["LCTRL", "LSHIFT"] {
        assert_eq!(press(&env, key), format!("down:{key},up:{key}"));
    }
}

#[test]
fn a_binding_is_looked_up_with_the_modifiers() {
    let env = env_with_recorder();
    env.exec("SetBindingClick('CTRL-A', 'BoundButton'); frame:SetPropagateKeyboardInput(true)")
        .unwrap();
    env.send_key_down("CTRL-A", None).unwrap();
    assert_eq!(take_log(&env), "OnKeyDown:A:true:false,bind:down");

    env.send_key_up("A");
    assert_eq!(take_log(&env), "bind:up");

    // ESCAPE is bound; SHIFT-ESCAPE is not and falls back to it.
    assert_eq!(
        press(&env, "SHIFT-ESCAPE"),
        "OnKeyDown:ESCAPE:false:true,bind:down,bind:up"
    );
    assert_eq!(
        press(&env, "ESCAPE"),
        "OnKeyDown:ESCAPE:false:false,bind:down,bind:up"
    );
}

#[test]
fn a_focused_editbox_gets_the_key_alone() {
    let env = env_with_focused_editbox();
    env.exec("box:SetScript('OnKeyDown', function(_, key) table.insert(log, key) end)")
        .unwrap();
    assert_eq!(press(&env, "CTRL-A"), "A,box:up");
}

/// `BoundButton` logs the mouse button and the edge of each click.
fn env_with_named_clicks() -> WowLuaEnv {
    let env = env_with_bound_key();
    env.exec(
        r#"
        BoundButton:SetScript("OnClick", function(_, name, down)
            table.insert(log, name .. (down and ":down" or ":up"))
        end)
        "#,
    )
    .expect("log the mouse button");
    env
}

fn hold(env: &WowLuaEnv, keys: &[&str]) {
    for key in keys {
        env.send_key_down(key, None).expect("hold the key");
    }
}

#[test]
fn a_binding_falls_back_over_the_modifier_subsets_and_sides() {
    let env = env_with_named_clicks();
    let order = [
        "LALT-LCTRL-LSHIFT-W",
        "ALT-CTRL-SHIFT-W",
        "LCTRL-LSHIFT-W",
        "CTRL-SHIFT-W",
        "LALT-LSHIFT-W",
        "ALT-SHIFT-W",
        "LALT-LCTRL-W",
        "ALT-CTRL-W",
        "LSHIFT-W",
        "SHIFT-W",
        "LCTRL-W",
        "CTRL-W",
        "LALT-W",
        "ALT-W",
        "W",
    ];
    for chord in order {
        env.exec(&format!(
            "SetBindingClick('{chord}', 'BoundButton', '{chord}')"
        ))
        .unwrap();
    }
    hold(&env, &["LALT", "LCTRL", "LSHIFT"]);
    take_log(&env);

    for chord in order {
        assert_eq!(press(&env, "W"), format!("{chord}:down,{chord}:up"));
        env.exec(&format!("SetBinding('{chord}')")).unwrap();
    }
    assert_eq!(press(&env, "W"), "");
}

#[test]
fn a_chord_binding_beats_the_override_of_a_smaller_chord() {
    let env = env_with_named_clicks();
    env.exec(
        r#"
        SetBindingClick("SHIFT-W", "BoundButton", "shift")
        SetBindingClick("W", "BoundButton", "plain")
        SetOverrideBindingClick(UIParent, false, "W", "BoundButton", "override")
        "#,
    )
    .unwrap();

    assert_eq!(press(&env, "SHIFT-W"), "shift:down,shift:up");
    assert_eq!(press(&env, "CTRL-W"), "override:down,override:up");
}

#[test]
fn the_release_looks_the_chord_of_the_press_up_again() {
    let env = env_with_named_clicks();
    env.exec(
        r#"
        SetBindingClick("SHIFT-W", "BoundButton", "shift")
        SetBindingClick("W", "BoundButton", "plain")
        "#,
    )
    .unwrap();

    // SHIFT is up before W: the chord of the press still has it.
    hold(&env, &["LSHIFT", "W"]);
    env.send_key_up("LSHIFT");
    env.send_key_up("W");
    assert_eq!(take_log(&env), "shift:down,shift:up");

    hold(&env, &["LSHIFT", "W"]);
    env.exec("SetBinding('SHIFT-W')").unwrap();
    env.send_key_up("W");
    assert_eq!(take_log(&env), "shift:down,plain:up");
}

#[test]
fn a_modifier_key_changes_its_modifier_and_signals_before_the_script() {
    let env = env_with_bound_key();
    env.exec(
        r#"
        local function record(script, key, ...)
            table.insert(log, strjoin(":", script, key, tostring(IsShiftKeyDown()), ...))
        end
        local frame = Listen("A")
        frame:SetScript("OnKeyDown", function(_, key) record("down", key) end)
        frame:SetScript("OnKeyUp", function(_, key) record("up", key) end)
        frame:RegisterEvent("MODIFIER_STATE_CHANGED")
        frame:SetScript("OnEvent", function(_, _, key, down) record("event", key, down) end)
        "#,
    )
    .unwrap();

    env.send_key_down("LSHIFT", None).unwrap();
    assert_eq!(take_log(&env), "event:LSHIFT:true:1,down:LSHIFT:true");
    env.send_key_repeat("LSHIFT", None).unwrap();
    assert_eq!(take_log(&env), "down:LSHIFT:true");
    env.send_key_down("RSHIFT", None).unwrap();
    assert_eq!(take_log(&env), "event:RSHIFT:true:1,down:RSHIFT:true");
    env.send_key_up("LSHIFT");
    assert_eq!(take_log(&env), "event:LSHIFT:true:0,up:LSHIFT:true");
    env.send_key_up("RSHIFT");
    assert_eq!(take_log(&env), "event:RSHIFT:false:0,up:RSHIFT:false");
    assert_eq!(press(&env, "F9"), "down:F9:false,up:F9:false");
}

#[test]
fn a_modifier_key_is_looked_up_without_its_own_modifier() {
    let env = env_with_bound_key();
    env.exec("SetBindingClick('LSHIFT', 'BoundButton')")
        .unwrap();

    assert_eq!(press(&env, "LSHIFT"), "bind:down,bind:up");
}

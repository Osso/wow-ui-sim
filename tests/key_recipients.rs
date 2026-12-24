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

    // ESCAPE is bound; SHIFT-ESCAPE is not, and the script gets ESCAPE.
    assert_eq!(press(&env, "SHIFT-ESCAPE"), "OnKeyDown:ESCAPE:false:true");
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

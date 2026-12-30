//! Input defaults and the script handlers that switch input on.
//! See `docs/specs/frame-input.md`.

use super::{TestCtx, load_test_xml};

/// Mouse clicks, mouse motion, mouse wheel, keyboard, gamepad buttons and
/// gamepad stick.
const DESCRIBE_INPUT: &str = r#"
function ZInput(f)
    local values = {
        f:IsMouseClickEnabled(), f:IsMouseMotionEnabled(),
        f:IsMouseWheelEnabled(), f:IsKeyboardEnabled(),
        f:IsGamePadButtonEnabled(), f:IsGamePadStickEnabled(),
    }
    for i, value in ipairs(values) do values[i] = value and "1" or "0" end
    return table.concat(values)
end
"#;

const MOUSE: &str = "110000";
const MOUSE_AND_KEYBOARD: &str = "110100";
const NONE: &str = "000000";
const WHEEL: &str = "001000";
const KEYBOARD: &str = "000100";
const PAD_BUTTON: &str = "000010";
const PAD_STICK: &str = "000001";

fn load_input_xml(suffix: &str, body: &str) -> TestCtx {
    let t = load_test_xml(suffix, &format!("<Ui>{body}</Ui>"));
    t.env.exec(DESCRIBE_INPUT).unwrap();
    t
}

fn assert_input(t: &TestCtx, cases: &[(&str, &str)]) {
    for (frame, expected) in cases {
        let actual: String = t.env.eval(&format!("return ZInput({frame})")).unwrap();
        assert_eq!(actual, *expected, "input of {frame}");
    }
}

#[test]
fn create_frame_gives_each_type_its_input_defaults() {
    let t = load_test_xml("input-defaults", "<Ui></Ui>");
    t.env.exec(DESCRIBE_INPUT).unwrap();

    for (kind, expected) in [
        ("Button", MOUSE),
        ("CheckButton", MOUSE),
        ("EditBox", MOUSE_AND_KEYBOARD),
        ("Slider", MOUSE),
        ("ColorSelect", MOUSE),
        ("Frame", NONE),
        ("StatusBar", NONE),
        ("ScrollFrame", NONE),
        ("MessageFrame", NONE),
        ("SimpleHTML", NONE),
        ("Cooldown", NONE),
        ("GameTooltip", NONE),
        ("Model", NONE),
        // Types outside the native table keep their input off.
        #[cfg(not(feature = "client-wrath"))]
        ("ModelScene", NONE),
        ("PlayerModel", NONE),
        ("Minimap", NONE),
    ] {
        let actual: String = t
            .env
            .eval(&format!("return ZInput(CreateFrame('{kind}'))"))
            .unwrap();
        assert_eq!(actual, expected, "{kind}");
    }
}

#[test]
fn each_xml_handler_switches_on_only_its_own_input() {
    let cases = [
        ("OnEnter", MOUSE),
        ("OnLeave", MOUSE),
        ("OnMouseDown", MOUSE),
        ("OnMouseUp", MOUSE),
        ("OnDragStart", MOUSE),
        ("OnMouseWheel", WHEEL),
        ("OnKeyDown", KEYBOARD),
        ("OnKeyUp", KEYBOARD),
        ("OnChar", KEYBOARD),
        ("OnGamePadButtonDown", PAD_BUTTON),
        ("OnGamePadButtonUp", PAD_BUTTON),
        ("OnGamePadStick", PAD_STICK),
        ("OnDragStop", NONE),
        ("OnReceiveDrag", NONE),
        ("OnClick", NONE),
        ("OnHyperlinkClick", NONE),
    ];
    let frames: String = cases
        .iter()
        .map(|(handler, _)| {
            format!(
                r#"<Frame name="Z{handler}" parent="UIParent">
                     <Scripts><{handler} method="Hide"/></Scripts>
                   </Frame>"#
            )
        })
        .collect();
    let t = load_input_xml("input-xml-handlers", &frames);

    for (handler, expected) in cases {
        assert_input(&t, &[(&format!("Z{handler}"), expected)]);
    }
}

/// `method=`, `function=` and inline text, on a template and an intrinsic type.
/// `KeyValues` sends the XML element through the generated chunk.
const ROUTES: &str = r#"
<Frame name="ZRouteTemplate" virtual="true">
    <Scripts>
        <OnEnter method="Hide"/>
        <OnMouseWheel function="ZRouteWheel"/>
        <OnKeyDown>local _ = key</OnKeyDown>
    </Scripts>
</Frame>
<Frame name="ZRouteIntrinsic" intrinsic="true">
    <Scripts>
        <OnEnter method="Hide" intrinsicOrder="postcall"/>
        <OnMouseWheel function="ZRouteWheel"/>
        <OnKeyDown intrinsicOrder="precall">local _ = key</OnKeyDown>
    </Scripts>
</Frame>
<Frame name="ZRouteHost" virtual="true">
    <Frames><Frame parentKey="Child" inherits="ZRouteTemplate"/></Frames>
</Frame>
<Frame name="ZRouteElement" parent="UIParent" inherits="ZRouteTemplate"/>
<Frame name="ZRouteSlowDrag" parent="UIParent">
    <KeyValues><KeyValue key="value" value="1" type="number"/></KeyValues>
    <Scripts><OnDragStart>local _ = button</OnDragStart></Scripts>
</Frame>
<Frame name="ZRouteSlowElement" parent="UIParent">
    <KeyValues><KeyValue key="value" value="1" type="number"/></KeyValues>
    <Scripts>
        <OnEnter method="Hide"/>
        <OnMouseWheel function="ZRouteWheel"/>
        <OnKeyDown>local _ = key</OnKeyDown>
    </Scripts>
</Frame>
"#;

#[test]
fn xml_scripts_switch_input_on_for_every_route() {
    let t = load_input_xml("input-xml-routes", ROUTES);
    t.env
        .exec(
            r#"
            ZRouteRuntime = CreateFrame("Frame", nil, UIParent, "ZRouteTemplate")
            ZRouteRuntimeHost = CreateFrame("Frame", nil, UIParent, "ZRouteHost")
            ZRouteOfType = CreateFrame("ZRouteIntrinsic", nil, UIParent)
            "#,
        )
        .unwrap();

    let all = "111100";
    assert_input(
        &t,
        &[
            ("ZRouteElement", all),
            ("ZRouteSlowDrag", MOUSE),
            ("ZRouteSlowElement", all),
            ("ZRouteRuntime", all),
            ("ZRouteRuntimeHost.Child", all),
            ("ZRouteOfType", all),
        ],
    );
}

const OPT_OUT: &str = r#"
<Frame name="ZQuietTemplate" virtual="true">
    <Scripts>
        <OnEnter autoEnableInput="false">self.entered = (self.entered or 0) + 1</OnEnter>
        <OnMouseDown method="Hide" autoEnableInput="false"/>
        <OnMouseWheel autoEnableInput="false">local _ = delta</OnMouseWheel>
        <OnKeyDown function="ZQuietKey" autoEnableInput="false"/>
    </Scripts>
</Frame>
<Frame name="ZQuietIntrinsic" intrinsic="true">
    <Scripts>
        <OnMouseDown method="Hide" intrinsicOrder="postcall" autoEnableInput="false"/>
    </Scripts>
</Frame>
<StatusBar name="ZQuietBarTemplate" virtual="true" enableMouseMotion="true">
    <Scripts><OnEnter method="Hide" autoEnableInput="false"/></Scripts>
</StatusBar>
<Frame name="ZQuietElement" parent="UIParent" inherits="ZQuietTemplate"/>
<Frame name="ZQuietSlowElement" parent="UIParent">
    <KeyValues><KeyValue key="value" value="1" type="number"/></KeyValues>
    <Scripts>
        <OnEnter autoEnableInput="false">local _ = self</OnEnter>
        <OnDragStart method="Hide" autoEnableInput="false"/>
    </Scripts>
</Frame>
<Frame name="ZQuietChain" parent="UIParent" inherits="ZQuietTemplate">
    <KeyValues><KeyValue key="value" value="1" type="number"/></KeyValues>
    <Scripts>
        <OnEnter inherit="prepend" autoEnableInput="false">self.second = self.entered</OnEnter>
    </Scripts>
</Frame>
<Frame name="ZQuietPartly" parent="UIParent">
    <Scripts>
        <OnEnter autoEnableInput="false">local _ = self</OnEnter>
        <OnMouseWheel>local _ = delta</OnMouseWheel>
    </Scripts>
</Frame>
<Frame name="ZKeptOn" parent="UIParent" enableMouse="true">
    <Scripts><OnEnter autoEnableInput="false">local _ = self</OnEnter></Scripts>
</Frame>
"#;

#[test]
fn auto_enable_input_false_stops_only_its_own_script() {
    let t = load_input_xml("input-xml-opt-out", OPT_OUT);
    t.env
        .exec(
            r#"
            ZQuietRuntime = CreateFrame("Frame", nil, UIParent, "ZQuietTemplate")
            ZQuietOfType = CreateFrame("ZQuietIntrinsic", nil, UIParent)
            ZQuietBar = CreateFrame("StatusBar", nil, UIParent, "ZQuietBarTemplate")
            "#,
        )
        .unwrap();

    assert_input(
        &t,
        &[
            ("ZQuietElement", NONE),
            ("ZQuietRuntime", NONE),
            ("ZQuietSlowElement", NONE),
            ("ZQuietChain", NONE),
            ("ZQuietOfType", NONE),
            // The attribute switches motion on; the script adds nothing.
            ("ZQuietBar", "010000"),
            ("ZQuietPartly", WHEEL),
            ("ZKeptOn", MOUSE),
        ],
    );
    t.assert_lua_true(
        "ZQuietElement:GetScript('OnEnter') ~= nil and ZQuietSlowElement:GetScript('OnDragStart') ~= nil",
        "the script is still set",
    );
    t.env
        .exec("ZQuietChain:GetScript('OnEnter')(ZQuietChain)")
        .unwrap();
    t.assert_lua_true("ZQuietChain.second == 1", "both chained handlers run");
}

/// `ZLua(handler)` is the input of a new frame after `SetScript`, `ZHook` after
/// `HookScript` without an existing script.
const LUA_INSTALLS: &str = r#"
    local function install(method, handler)
        local f = CreateFrame("Frame", nil, UIParent)
        f[method](f, handler, function() end)
        return ZInput(f)
    end
    function ZLua(handler) return install("SetScript", handler) end
    function ZHook(handler) return install("HookScript", handler) end
"#;

#[test]
fn a_lua_script_switches_input_on_except_for_drag_start() {
    let t = load_input_xml("input-lua-handlers", "");
    t.env.exec(LUA_INSTALLS).unwrap();
    let mut cases = vec![
        ("OnEnter", MOUSE),
        ("OnLeave", MOUSE),
        ("OnMouseDown", MOUSE),
        ("OnMouseUp", MOUSE),
        ("OnMouseWheel", WHEEL),
        ("OnKeyDown", KEYBOARD),
        ("OnKeyUp", KEYBOARD),
        ("OnChar", KEYBOARD),
        ("OnGamePadStick", PAD_STICK),
        ("OnDragStart", NONE),
        ("OnDragStop", NONE),
        ("OnReceiveDrag", NONE),
        ("OnHide", NONE),
    ];
    // Wrath frames have no gamepad button scripts.
    if !cfg!(feature = "client-wrath") {
        cases.push(("OnGamePadButtonDown", PAD_BUTTON));
        cases.push(("OnGamePadButtonUp", PAD_BUTTON));
    }

    for (handler, expected) in cases {
        for install in ["ZLua", "ZHook"] {
            let actual: String = t
                .env
                .eval(&format!("return {install}('{handler}')"))
                .unwrap();
            assert_eq!(actual, expected, "{install} {handler}");
        }
    }
}

#[test]
fn a_hook_on_an_existing_script_and_a_nil_script_leave_input_alone() {
    let t = load_input_xml("input-lua-unchanged", "");
    t.env
        .exec(
            r#"
            ZHooked = CreateFrame("Frame", nil, UIParent)
            ZHooked:SetScript("OnEnter", function() end)
            ZHooked:EnableMouse(false)
            ZHooked:HookScript("OnEnter", function() end)

            ZReplaced = CreateFrame("Frame", nil, UIParent)
            ZReplaced:SetScript("OnEnter", function() end)
            ZReplaced:EnableMouse(false)
            ZReplaced:SetScript("OnEnter", function() end)

            ZCleared = CreateFrame("Frame", nil, UIParent)
            ZCleared:SetScript("OnMouseWheel", function() end)
            ZCleared:SetScript("OnMouseWheel", nil)

            ZNever = CreateFrame("Frame", nil, UIParent)
            ZNever:SetScript("OnKeyDown", nil)
            "#,
        )
        .unwrap();

    assert_input(
        &t,
        &[
            ("ZHooked", NONE),
            ("ZReplaced", MOUSE),
            ("ZCleared", WHEEL),
            ("ZNever", NONE),
        ],
    );
}

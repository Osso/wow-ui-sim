//! Input and behaviour attributes of XML nodes, on each creation route.
//! See `docs/specs/xml-frame-attributes.md`.

use super::{TestCtx, load_test_xml};

/// toplevel, movable, resizable, clampedToScreen, flattenRenderLayers,
/// dontSavePosition, mouse clicks, mouse motion, keyboard, hit rect insets.
const DESCRIBE_FLAGS: &str = r#"
function ZNodeFlags(f)
    local l, r, t, b = f:GetHitRectInsets()
    local values = {
        f:IsToplevel(), f:IsMovable(), f:IsResizable(), f:IsClampedToScreen(),
        f:GetFlattensRenderLayers(), f:GetDontSavePosition(),
        f:IsMouseClickEnabled(), f:IsMouseMotionEnabled(), f:IsKeyboardEnabled(),
    }
    for i, value in ipairs(values) do values[i] = value and "1" or "0" end
    return table.concat(values) .. " " .. l .. "," .. r .. "," .. t .. "," .. b
end
"#;

const ALL_ON: &str = "111111111 1,2,3,4";
const NONE: &str = "000000000 0,0,0,0";
/// `false` switches the behaviour flags off and leaves mouse and keyboard on.
const OFF_OVER_ON: &str = "000000111 1,2,3,4";
const PARTIAL: &str = "101111111 9,0,0,0";

const TEMPLATES: &str = r#"
<Frame name="ZFlagsOnTemplate" virtual="true" toplevel="true" movable="true"
       resizable="true" clampedToScreen="true" flattenRenderLayers="true"
       dontSavePosition="true" enableMouse="true" enableKeyboard="true">
    <HitRectInsets left="1" right="2" top="3" bottom="4"/>
</Frame>
<Frame name="ZFlagsOffTemplate" virtual="true" toplevel="false" movable="false"
       resizable="false" clampedToScreen="false" flattenRenderLayers="false"
       dontSavePosition="false" enableMouse="false" enableMouseClicks="false"
       enableMouseMotion="false" enableKeyboard="false"/>
<Frame name="ZFlagsPartialTemplate" virtual="true" inherits="ZFlagsOnTemplate" movable="false">
    <HitRectInsets left="9"/>
</Frame>
<Frame name="ZFlagsIntrinsic" intrinsic="true" toplevel="true" movable="true"
       resizable="true" clampedToScreen="true" flattenRenderLayers="true"
       dontSavePosition="true" enableMouse="true" enableKeyboard="true">
    <HitRectInsets left="1" right="2" top="3" bottom="4"/>
</Frame>
"#;

fn load_flags_xml(suffix: &str, body: &str) -> TestCtx {
    let xml = format!("<Ui>{TEMPLATES}{body}</Ui>");
    let t = load_test_xml(suffix, &xml);
    t.env.exec(DESCRIBE_FLAGS).unwrap();
    t
}

fn assert_flags(t: &TestCtx, cases: &[(&str, &str)]) {
    for (frame, expected) in cases {
        let actual: String = t.env.eval(&format!("return ZNodeFlags({frame})")).unwrap();
        assert_eq!(actual, *expected, "flags of {frame}");
    }
}

#[test]
fn xml_elements_apply_inherited_and_own_flags() {
    let t = load_flags_xml(
        "node-flags-element",
        r#"
        <Frame name="ZElementPlain" parent="UIParent"/>
        <Frame name="ZElementInherits" parent="UIParent" inherits="ZFlagsOnTemplate"/>
        <Frame name="ZElementOff" parent="UIParent" inherits="ZFlagsOnTemplate"
               toplevel="false" movable="false" resizable="false" clampedToScreen="false"
               flattenRenderLayers="false" dontSavePosition="false" enableMouse="false"
               enableMouseClicks="false" enableMouseMotion="false" enableKeyboard="false"/>
        <Frame name="ZElementPartial" parent="UIParent" inherits="ZFlagsOnTemplate"
               movable="false">
            <HitRectInsets left="9"/>
        </Frame>
        <Frame name="ZElementOwn" parent="UIParent" toplevel="true" movable="true"
               resizable="true" clampedToScreen="true" flattenRenderLayers="true"
               dontSavePosition="true" enableMouse="true" enableKeyboard="true">
            <HitRectInsets left="1" right="2" top="3" bottom="4"/>
        </Frame>
        <Frame name="ZElementHost" parent="UIParent">
            <Frames>
                <Frame parentKey="Child" inherits="ZFlagsOnTemplate" movable="false">
                    <HitRectInsets left="9"/>
                </Frame>
            </Frames>
        </Frame>
        "#,
    );

    assert_flags(
        &t,
        &[
            ("ZElementPlain", NONE),
            ("ZElementInherits", ALL_ON),
            ("ZElementOff", OFF_OVER_ON),
            ("ZElementPartial", PARTIAL),
            ("ZElementOwn", ALL_ON),
            ("ZElementHost.Child", PARTIAL),
        ],
    );
}

#[test]
fn create_frame_templates_apply_flags_in_order() {
    let t = load_flags_xml("node-flags-runtime", "");
    t.env
        .exec(
            r#"
            ZRuntimeOn = CreateFrame("Frame", nil, UIParent, "ZFlagsOnTemplate")
            ZRuntimeOff = CreateFrame("Frame", nil, UIParent, "ZFlagsOnTemplate, ZFlagsOffTemplate")
            ZRuntimeOnLast = CreateFrame("Frame", nil, UIParent, "ZFlagsOffTemplate, ZFlagsOnTemplate")
            ZRuntimePartial = CreateFrame("Frame", nil, UIParent, "ZFlagsPartialTemplate")
            "#,
        )
        .unwrap();

    assert_flags(
        &t,
        &[
            ("ZRuntimeOn", ALL_ON),
            ("ZRuntimeOff", OFF_OVER_ON),
            ("ZRuntimeOnLast", ALL_ON),
            ("ZRuntimePartial", PARTIAL),
        ],
    );
}

#[test]
fn template_children_apply_inherited_and_own_flags() {
    let t = load_flags_xml(
        "node-flags-template-child",
        r#"
        <Frame name="ZFlagsHostTemplate" virtual="true">
            <Frames>
                <Frame parentKey="Inherits" inherits="ZFlagsOnTemplate"/>
                <Frame parentKey="Off" inherits="ZFlagsOnTemplate" toplevel="false"
                       movable="false" resizable="false" clampedToScreen="false"
                       flattenRenderLayers="false" dontSavePosition="false"
                       enableMouse="false" enableKeyboard="false"/>
                <Frame parentKey="Partial" inherits="ZFlagsOnTemplate" movable="false">
                    <HitRectInsets left="9"/>
                </Frame>
                <Frame parentKey="Own" toplevel="true" movable="true" resizable="true"
                       clampedToScreen="true" flattenRenderLayers="true"
                       dontSavePosition="true" enableMouse="true" enableKeyboard="true">
                    <HitRectInsets left="1" right="2" top="3" bottom="4"/>
                </Frame>
            </Frames>
        </Frame>
        "#,
    );
    t.env
        .exec("ZHost = CreateFrame('Frame', nil, UIParent, 'ZFlagsHostTemplate')")
        .unwrap();

    assert_flags(
        &t,
        &[
            ("ZHost.Inherits", ALL_ON),
            ("ZHost.Off", OFF_OVER_ON),
            ("ZHost.Partial", PARTIAL),
            ("ZHost.Own", ALL_ON),
        ],
    );
}

#[test]
fn intrinsic_flags_apply_before_templates() {
    let t = load_flags_xml("node-flags-intrinsic", "");
    t.env
        .exec(
            r#"
            ZIntrinsicOnly = CreateFrame("ZFlagsIntrinsic", nil, UIParent)
            ZIntrinsicOff = CreateFrame("ZFlagsIntrinsic", nil, UIParent, "ZFlagsOffTemplate")
            "#,
        )
        .unwrap();

    assert_flags(
        &t,
        &[("ZIntrinsicOnly", ALL_ON), ("ZIntrinsicOff", OFF_OVER_ON)],
    );
}

#[test]
fn mouse_attributes_switch_their_own_input() {
    let t = load_flags_xml(
        "node-flags-mouse",
        r#"
        <Frame name="ZClicksTemplate" virtual="true" enableMouseClicks="true"/>
        <Frame name="ZMotionTemplate" virtual="true" enableMouseMotion="true"/>
        <Frame name="ZClicksElement" parent="UIParent" enableMouseClicks="true"/>
        <Frame name="ZMotionElement" parent="UIParent" enableMouseMotion="true"/>
        <Button name="ZButtonOptOut" parent="UIParent" enableMouse="false"
                enableMouseClicks="false" enableMouseMotion="false"/>
        "#,
    );
    t.env
        .exec(
            r#"
            ZClicksRuntime = CreateFrame("Frame", nil, UIParent, "ZClicksTemplate")
            ZMotionRuntime = CreateFrame("Frame", nil, UIParent, "ZMotionTemplate")
            ZButtonRuntime = CreateFrame("Button", nil, UIParent, "ZFlagsOffTemplate")
            "#,
        )
        .unwrap();

    let clicks = "000000100 0,0,0,0";
    let motion = "000000010 0,0,0,0";
    let both = "000000110 0,0,0,0";
    assert_flags(
        &t,
        &[
            ("ZClicksElement", clicks),
            ("ZClicksRuntime", clicks),
            ("ZMotionElement", motion),
            ("ZMotionRuntime", motion),
            // `false` does not switch off the Button default.
            ("ZButtonOptOut", both),
            ("ZButtonRuntime", both),
        ],
    );
}

#[test]
fn id_is_not_inherited_from_templates() {
    let t = load_flags_xml(
        "node-flags-id",
        r#"
        <Frame name="ZIdTemplate" virtual="true" id="7"/>
        <Frame name="ZIdInherits" parent="UIParent" inherits="ZIdTemplate"/>
        <Frame name="ZIdOwn" parent="UIParent" inherits="ZIdTemplate" id="3"/>
        <Frame name="ZIdHostTemplate" virtual="true">
            <Frames>
                <Frame parentKey="Inherits" inherits="ZIdTemplate"/>
                <Frame parentKey="Own" inherits="ZIdTemplate" id="3"/>
            </Frames>
        </Frame>
        "#,
    );
    t.env
        .exec(
            r#"
            ZIdRuntime = CreateFrame("Frame", nil, UIParent, "ZIdTemplate")
            ZIdHost = CreateFrame("Frame", nil, UIParent, "ZIdHostTemplate")
            "#,
        )
        .unwrap();

    t.assert_lua_str(
        "return table.concat({ ZIdInherits:GetID(), ZIdOwn:GetID(), ZIdRuntime:GetID(), \
         ZIdHost.Inherits:GetID(), ZIdHost.Own:GetID() }, ',')",
        "0,3,0,0,3",
    );
}

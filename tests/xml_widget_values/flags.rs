//! XML attributes that set one flag, number or list of a widget: from a template, and cleared or
//! replaced by the element.

use std::collections::HashSet;
use wow_ui_sim::lua_api::WowLuaEnv;

fn load_xml(body: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("Flags.xml"), format!("<Ui>{body}</Ui>")).unwrap();
    let toc = dir.path().join("Flags.toc");
    std::fs::write(&toc, "## Title: Flags\nFlags.xml\n").unwrap();
    let loaded = wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    assert!(loaded.warnings.is_empty(), "SETUP: {:?}", loaded.warnings);
    env
}

fn buttons<const N: usize>(names: [&str; N]) -> HashSet<String> {
    names.map(str::to_owned).into()
}

#[test]
fn xml_text_and_value_attributes_reach_the_widget() {
    let env = load_xml(
        r#"
        <EditBox name="FlagNumericTemplate" virtual="true" numeric="true" countInvisibleLetters="true"/>
        <EditBox name="FlagNumeric" inherits="FlagNumericTemplate"/>
        <EditBox name="FlagNumericOff" inherits="FlagNumericTemplate" numeric="false" countInvisibleLetters="false"/>
        <Slider name="FlagStepTemplate" virtual="true" minValue="0" maxValue="10" valueStep="4" defaultValue="5"/>
        <Slider name="FlagStep" inherits="FlagStepTemplate"/>
        <Slider name="FlagStepOwn" inherits="FlagStepTemplate" valueStep="2" defaultValue="6"/>
        <CheckButton name="FlagChecked" checked="true"/>
        <CheckButton name="FlagUnchecked"/>
        <SimpleHTML name="FlagLinks" hyperlinkFormat="[%s](%s)"/>
        <Frame name="FlagText"><Layers><Layer>
            <FontString parentKey="On" font="GameFontNormal" nonspacewrap="true"/>
            <FontString parentKey="Plain" font="GameFontNormal"/>
        </Layer></Layers></Frame>"#,
    );
    env.exec(
        r#"
        assert(FlagNumeric:IsNumeric() and FlagNumeric:IsCountInvisibleLetters(), "numeric")
        assert(not FlagNumericOff:IsNumeric() and not FlagNumericOff:IsCountInvisibleLetters(), "numeric off")
        assert(FlagStep:GetValueStep() == 4 and FlagStep:GetValue() == 4, "inherited step")
        assert(FlagStepOwn:GetValueStep() == 2 and FlagStepOwn:GetValue() == 6, "own step")
        assert(FlagChecked:GetChecked() and not FlagUnchecked:GetChecked(), "checked")
        assert(FlagLinks:GetHyperlinkFormat() == "[%s](%s)", "hyperlinkFormat")
        assert(FlagText.On:CanNonSpaceWrap() and not FlagText.Plain:CanNonSpaceWrap(), "nonspacewrap")
    "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn xml_layout_flags_reach_frames_and_regions() {
    let flags = r#"ignoreParentAlpha="true" ignoreParentScale="true" collapsesLayout="true""#;
    let off = r#"ignoreParentAlpha="false" ignoreParentScale="false" collapsesLayout="false""#;
    let env = load_xml(&format!(
        r#"
        <Texture name="FlagTexture" virtual="true" {flags}/>
        <FontString name="FlagString" virtual="true" {flags}/>
        <Frame name="FlagFrame" virtual="true" {flags}/>
        <Frame name="FlagHost" alpha="0.5" scale="2">
            <Layers><Layer>
                <Texture parentKey="Texture" inherits="FlagTexture"/>
                <FontString parentKey="String" inherits="FlagString"/>
            </Layer></Layers>
            <Frames>
                <Frame parentKey="On" inherits="FlagFrame"/>
                <Frame parentKey="Off" inherits="FlagFrame" {off}/>
            </Frames>
        </Frame>"#
    ));
    env.exec(
        r#"
        for _, key in ipairs({ "Texture", "String", "On" }) do
            local object = FlagHost[key]
            assert(object:IsIgnoringParentAlpha() and object:IsIgnoringParentScale(), key)
            assert(object:CollapsesLayout(), key .. " collapsesLayout")
        end
        local on, off = FlagHost.On, FlagHost.Off
        assert(not off:IsIgnoringParentAlpha() and not off:IsIgnoringParentScale(), "off")
        assert(not off:CollapsesLayout(), "off collapsesLayout")
        assert(on:GetEffectiveAlpha() == 1 and on:GetEffectiveScale() == 1, "independent frame")
        assert(math.abs(off:GetEffectiveAlpha() - 0.5) < 0.01, "alpha of the parent")
        assert(off:GetEffectiveScale() == FlagHost:GetEffectiveScale(), "scale of the parent")
    "#,
    )
    .unwrap();
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn xml_round_layout_reaches_frames_and_regions() {
    let env = load_xml(
        r#"
        <Texture name="RoundTexture" virtual="true" roundLayoutToNearestPixel="true"/>
        <Frame name="RoundTemplate" virtual="true" roundLayoutToNearestPixel="true"/>
        <Frame name="RoundHost" inherits="RoundTemplate"><Layers><Layer>
            <Texture parentKey="On" inherits="RoundTexture"/>
            <Texture parentKey="Off" inherits="RoundTexture" roundLayoutToNearestPixel="false"/>
        </Layer></Layers></Frame>"#,
    );
    env.exec(
        r#"
        assert(RoundHost:GetRoundLayoutToNearestPixel(), "frame")
        assert(RoundHost.On:GetRoundLayoutToNearestPixel(), "texture")
        assert(not RoundHost.Off:GetRoundLayoutToNearestPixel(), "texture off")
    "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn xml_button_lists_replace_the_list_of_the_template() {
    let env = load_xml(
        r#"
        <Frame name="ListTemplate" virtual="true" registerForDrag="LeftButton" passThroughButtons="LeftButton, RightButton"/>
        <Frame name="ListInherited" inherits="ListTemplate"/>
        <Frame name="ListOwn" inherits="ListTemplate" registerForDrag="RightButton" passThroughButtons="MiddleButton"/>"#,
    );
    let sim = env.state().borrow();
    let lists = |name: &str| {
        let id = sim.widgets.get_id_by_name(name).unwrap();
        let frame = sim.widgets.get(id).unwrap();
        (
            frame.registered_drag_buttons.clone(),
            frame.pass_through_buttons.clone(),
        )
    };
    assert_eq!(
        lists("ListInherited"),
        (
            buttons(["LeftButton"]),
            buttons(["leftbutton", "rightbutton"])
        )
    );
    assert_eq!(
        lists("ListOwn"),
        (buttons(["RightButton"]), buttons(["middlebutton"]))
    );
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn stock_templates_apply_their_xml_flags() {
    let env = crate::common::panel_fixtures::started_panel_env();
    env.exec(
        r#"
        local function Check(kind, template, method, expected)
            local frame = CreateFrame(kind, nil, UIParent, template)
            local value = frame[method](frame)
            assert(value == expected, template .. ":" .. method .. " is " .. tostring(value))
        end
        Check("Frame", "EditModeSystemSelectionBaseTemplate", "IsIgnoringParentAlpha", true)
        Check("Frame", "NamePlateFullBorderTemplate", "IsIgnoringParentScale", true)
        Check("Frame", "StatusTrackingBarTemplate", "HasFixedFrameStrata", true)
        Check("EditBox", "NumericInputBoxTemplate", "IsNumeric", true)
        Check("EditBox", "ChatFrameEditBoxTemplate", "GetVisibleTextByteLimit", 255)
        CreateFrame("Frame", "StockDragFrame", UIParent, "EditModeSystemSelectionBaseTemplate")
    "#,
    )
    .unwrap();
    // Blizzard_CooldownViewer.toc: AllowLoadGameType: standard.
    #[cfg(not(classic_client_api))]
    env.exec(
        "assert(CreateFrame('Frame', nil, UIParent, 'CooldownViewerSettingsItemTemplate')
             :IsIgnoringChildrenForBounds() == true)",
    )
    .unwrap();
    let sim = env.state().borrow();
    let id = sim.widgets.get_id_by_name("StockDragFrame").unwrap();
    let drag = &sim.widgets.get(id).unwrap().registered_drag_buttons;
    assert_eq!(*drag, buttons(["LeftButton"]));
}

/// The stock popup calls no SetFocus for this dialog. After the login no box has the focus,
/// so the key bindings work.
#[test]
fn a_stock_popup_with_an_edit_box_takes_the_free_focus() {
    let env = crate::common::panel_fixtures::started_panel_env();
    let focused = env.state().borrow().focused_frame_id;
    assert_eq!(focused, None, "focus after the login");
    env.exec(
        r#"
        StaticPopupDialogs["Z_AUTO_FOCUS"] = {
            text = "Name", button1 = "OK", hasEditBox = 1, timeout = 0, hideOnEscape = 1,
        }
        local dialog = StaticPopup_Show("Z_AUTO_FOCUS")
        local box = dialog.EditBox or dialog.editBox
        assert(box:IsVisible() and box:HasFocus(), "the popup box has the focus")
        StaticPopup_Hide("Z_AUTO_FOCUS")
        assert(not box:HasFocus(), "the closed popup leaves the focus")
    "#,
    )
    .unwrap();
}

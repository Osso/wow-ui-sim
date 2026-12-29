//! `GetName` of the textures that a button or slider slot makes from XML.
//! Contract: `docs/specs/slot-texture-names.md`.

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

const XML: &str = r#"<Ui>
  <CheckButton name="SlotNameBase" virtual="true">
    <NormalTexture name="$parentBaseNormal" file="Interface\Buttons\WHITE8X8"/>
    <PushedTexture name="$parentPushed" file="Interface\Buttons\WHITE8X8"/>
    <DisabledTexture name="$parentDisabled" file="Interface\Buttons\WHITE8X8"/>
    <HighlightTexture name="$parentHighlight" file="Interface\Buttons\WHITE8X8"/>
    <CheckedTexture name="$parentChecked" file="Interface\Buttons\WHITE8X8"/>
    <DisabledCheckedTexture file="Interface\Buttons\WHITE8X8"/>
  </CheckButton>
  <CheckButton name="SlotNameDerived" virtual="true" inherits="SlotNameBase">
    <NormalTexture name="$parentDerivedNormal" file="Interface\Buttons\WHITE8X8"/>
  </CheckButton>
  <CheckButton name="SlotNameXml" parent="UIParent" inherits="SlotNameBase"/>
  <CheckButton name="SlotNameXmlDerived" parent="UIParent" inherits="SlotNameDerived"/>
  <Frame name="SlotNameTaken" parent="UIParent"/>
  <Button name="SlotNameSecond" parent="UIParent">
    <NormalTexture name="SlotNameTaken" file="Interface\Buttons\WHITE8X8"/>
  </Button>
  <Slider name="SlotNameSlider" parent="UIParent">
    <ThumbTexture name="$parentThumb" file="Interface\Buttons\WHITE8X8"/>
  </Slider>
</Ui>"#;

fn env_with_xml() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let toc = dir.path().join("SlotNames.toc");
    std::fs::write(&toc, "## Title: SlotNames\nSlots.xml\n").unwrap();
    std::fs::write(dir.path().join("Slots.xml"), XML).unwrap();
    load_addon(&env.loader_env(), &toc).unwrap();
    env.exec(
        r#"
        function CheckSlotName(texture, expected)
            assert(texture:GetName() == expected, tostring(texture:GetName()))
            assert(_G[expected] == texture, expected)
        end
        "#,
    )
    .unwrap();
    env
}

#[test]
fn named_button_slots_have_their_expanded_names() {
    env_with_xml()
        .exec(
            r#"
            CreateFrame("CheckButton", "SlotNameLua", UIParent, "SlotNameBase")
            for _, owner in ipairs({"SlotNameXml", "SlotNameLua"}) do
                local button = _G[owner]
                CheckSlotName(button:GetNormalTexture(), owner .. "BaseNormal")
                CheckSlotName(button:GetPushedTexture(), owner .. "Pushed")
                CheckSlotName(button:GetDisabledTexture(), owner .. "Disabled")
                CheckSlotName(button:GetHighlightTexture(), owner .. "Highlight")
                CheckSlotName(button:GetCheckedTexture(), owner .. "Checked")
            end
            "#,
        )
        .unwrap();
}

#[test]
fn a_slot_without_a_declared_name_has_no_name() {
    env_with_xml()
        .exec(
            r#"
            assert(SlotNameXml:GetDisabledCheckedTexture():GetName() == nil)
            local button = CreateFrame("Button", "SlotNamePlain", UIParent)
            button:SetNormalTexture("Interface\\Buttons\\WHITE8X8")
            assert(button:GetNormalTexture():GetName() == nil)
            "#,
        )
        .unwrap();
}

#[test]
fn the_most_derived_template_names_the_slot() {
    env_with_xml()
        .exec(
            r#"
            CreateFrame("CheckButton", "SlotNameLuaDerived", UIParent, "SlotNameDerived")
            for _, owner in ipairs({"SlotNameXmlDerived", "SlotNameLuaDerived"}) do
                CheckSlotName(_G[owner]:GetNormalTexture(), owner .. "DerivedNormal")
            end
            "#,
        )
        .unwrap();
}

#[test]
fn a_taken_name_stays_with_its_first_owner() {
    let env = env_with_xml();
    env.exec(
        r#"
        local texture = SlotNameSecond:GetNormalTexture()
        assert(texture:GetName() == "SlotNameTaken")
        assert(SlotNameTaken ~= texture and SlotNameTaken:GetObjectType() == "Frame")
        "#,
    )
    .unwrap();
    let state = env.state().borrow();
    let owner = state.widgets.get_by_name("SlotNameTaken").unwrap();
    assert_eq!(owner.widget_type, wow_ui_sim::widget::WidgetType::Frame);
}

#[test]
fn a_named_slider_thumb_has_its_expanded_name() {
    env_with_xml()
        .exec(r#"CheckSlotName(SlotNameSlider:GetThumbTexture(), "SlotNameSliderThumb")"#)
        .unwrap();
}

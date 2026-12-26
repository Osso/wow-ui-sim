use super::*;

#[test]
fn button_text_without_anchors_uses_justify_h_default_point() {
    let ctx = load_test_xml(
        "button-text-justify-h-default-anchor",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Button name="DefaultButtonTextAnchorLeft" parent="UIParent">
                <ButtonText name="$parentText" inherits="GameFontNormal" text="BL" justifyH="LEFT" justifyV="TOP"/>
            </Button>
            <Button name="DefaultButtonTextAnchorCenter" parent="UIParent">
                <ButtonText name="$parentText" inherits="GameFontNormal" text="BC" justifyH="CENTER" justifyV="MIDDLE"/>
            </Button>
            <Button name="DefaultButtonTextAnchorRight" parent="UIParent">
                <ButtonText name="$parentText" inherits="GameFontNormal" text="BR" justifyH="RIGHT" justifyV="BOTTOM"/>
            </Button>
            <Button name="DefaultButtonTextAnchorTopOnly" parent="UIParent">
                <ButtonText name="$parentText" inherits="GameFontNormal" text="BT" justifyH="LEFT" justifyV="BOTTOM">
                    <Anchors><Anchor point="TOP"/></Anchors>
                </ButtonText>
            </Button>
        </Ui>
        "#,
    );

    ctx.assert_lua_str(
        r#"
        return (function()
            local cases = {
                { DefaultButtonTextAnchorLeftText, DefaultButtonTextAnchorLeft, "LEFT" },
                { DefaultButtonTextAnchorCenterText, DefaultButtonTextAnchorCenter, "CENTER" },
                { DefaultButtonTextAnchorRightText, DefaultButtonTextAnchorRight, "RIGHT" },
                { DefaultButtonTextAnchorTopOnlyText, DefaultButtonTextAnchorTopOnly, "TOP" },
            }

            local results = {}
            for index, case in ipairs(cases) do
                local region, parent, expected = case[1], case[2], case[3]
                local point, relativeTo, relativePoint, x, y = region:GetPoint(1)
                results[index] = tostring(
                    region:GetNumPoints() == 1
                        and point == expected
                        and relativeTo == parent
                        and relativePoint == expected
                        and x == 0
                        and y == 0
                )
            end

            return table.concat(results, "|")
        end)()
        "#,
        "true|true|true|true",
    );
}

#[test]
fn justify_probe_editbox_regions_cover_size_and_inset_variants() {
    let ctx = load_test_xml(
        "justify-probe-editbox-region-variants",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <EditBox name="JustifyEditBoxNoSize" parent="UIParent">
                <Size x="180" y="32"/>
                <FontString name="$parentText" inherits="GameFontNormal" text="EditText"/>
            </EditBox>
            <EditBox name="JustifyEditBoxSized" parent="UIParent">
                <Size x="180" y="32"/>
                <FontString name="$parentText" inherits="GameFontNormal" text="EditSized">
                    <Size x="120" y="18"/>
                </FontString>
            </EditBox>
            <EditBox name="JustifyEditBoxInset" parent="UIParent">
                <Size x="180" y="32"/>
                <TextInsets left="7" right="11" top="13" bottom="17"/>
                <FontString name="$parentText" inherits="GameFontNormal" text="EditInset"/>
            </EditBox>
        </Ui>
        "#,
    );

    ctx.assert_lua_str(
        r#"
        return (function()
            local noSizeRegion = JustifyEditBoxNoSize:GetRegions()
            local sizedRegion = JustifyEditBoxSized:GetRegions()
            local insetRegion = JustifyEditBoxInset:GetRegions()
            local left, right, top, bottom = JustifyEditBoxInset:GetTextInsets()
            return table.concat({
                tostring(noSizeRegion ~= nil and noSizeRegion:GetObjectType() == "FontString"),
                tostring(sizedRegion ~= nil and sizedRegion:GetObjectType() == "FontString"),
                tostring(insetRegion ~= nil and insetRegion:GetObjectType() == "FontString"),
                tostring(noSizeRegion ~= nil and noSizeRegion:GetNumPoints() == 0),
                tostring(sizedRegion ~= nil and sizedRegion:GetNumPoints() == 0),
                tostring(insetRegion ~= nil and insetRegion:GetNumPoints() == 0),
                tostring(left == 7 and right == 11 and top == 13 and bottom == 17),
                tostring(JustifyEditBoxNoSizeText == nil),
                tostring(JustifyEditBoxSizedText == nil),
                tostring(JustifyEditBoxInsetText == nil),
            }, "|")
        end)()
        "#,
        "true|true|true|true|true|true|true|true|true|true",
    );
}

#[test]
fn justify_probe_message_regions_stay_absent_with_owner_insets() {
    let ctx = load_test_xml(
        "justify-probe-message-regions",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="JustifyMessageOwnerParent" parent="UIParent" hidden="true"/>
        </Ui>
        "#,
    );

    ctx.assert_lua_str(
        r#"
        return (function()
            local function createMessageFrame(frameType, name, withInsets)
                local frame = CreateFrame(frameType, name, JustifyMessageOwnerParent)
                frame:SetSize(180, 32)
                frame:SetFontObject(GameFontNormal)
                frame:SetJustifyH("RIGHT")
                frame:SetJustifyV("BOTTOM")
                if withInsets then
                    frame:SetTextInsets(7, 11, 13, 17)
                end
                frame:AddMessage(withInsets and "Inset" or "Text")
                return frame
            end

            local function hasFontStringRegion(frame)
                for _, region in ipairs({ frame:GetRegions() }) do
                    if region:GetObjectType() == "FontString" then
                        return true
                    end
                end
                return false
            end

            local message = createMessageFrame("MessageFrame", "JustifyMessageFrame", false)
            local messageInset = createMessageFrame("MessageFrame", "JustifyMessageFrameInset", true)
            local scrolling = createMessageFrame("ScrollingMessageFrame", "JustifyScrollingMessageFrame", false)
            local scrollingInset = createMessageFrame("ScrollingMessageFrame", "JustifyScrollingMessageFrameInset", true)
            local ml, mr, mt, mb = messageInset:GetTextInsets()
            local sl, sr, st, sb = scrollingInset:GetTextInsets()

            return table.concat({
                tostring(message:GetNumPoints() == 0),
                tostring(messageInset:GetNumPoints() == 0),
                tostring(scrolling:GetNumPoints() == 0),
                tostring(scrollingInset:GetNumPoints() == 0),
                tostring(not hasFontStringRegion(message)),
                tostring(not hasFontStringRegion(messageInset)),
                tostring(not hasFontStringRegion(scrolling)),
                tostring(not hasFontStringRegion(scrollingInset)),
                tostring(ml == 7 and mr == 11 and mt == 13 and mb == 17),
                tostring(sl == 7 and sr == 11 and st == 13 and sb == 17),
            }, "|")
        end)()
        "#,
        "true|true|true|true|true|true|true|true|true|true",
    );
}

#[test]
fn editbox_xml_text_insets_do_not_anchor_backing_fontstring() {
    let ctx = load_test_xml(
        "editbox-text-insets-fontstring-anchor",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <EditBox name="DefaultEditBoxTextInsets" parent="UIParent">
                <Size><AbsDimension x="180" y="32"/></Size>
                <TextInsets left="7" right="11" top="13" bottom="17"/>
                <FontString name="$parentText" inherits="GameFontNormal" text="EditText" justifyH="RIGHT"/>
            </EditBox>
        </Ui>
        "#,
    );

    ctx.assert_lua_str(
        r#"
        return (function()
            local left, right, top, bottom = DefaultEditBoxTextInsets:GetTextInsets()
            local region = DefaultEditBoxTextInsets:GetRegions()
            return table.concat({
                tostring(left == 7),
                tostring(right == 11),
                tostring(top == 13),
                tostring(bottom == 17),
                tostring(region ~= nil and region:GetObjectType() == "FontString"),
                tostring(region ~= nil and region:GetNumPoints() == 0),
                tostring(DefaultEditBoxTextInsetsText == nil),
            }, "|")
        end)()
        "#,
        "true|true|true|true|true|true|true",
    );
}

#[test]
fn message_frame_font_string_element_gives_the_frame_its_text_properties() {
    let ctx = load_test_xml(
        "message-frame-font-string-element",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <MessageFrame name="OwnTextErrors" parent="UIParent">
                <FontString inherits="GameFontNormal" justifyH="LEFT"/>
            </MessageFrame>
            <ScrollingMessageFrame name="OwnTextChatTemplate" virtual="true">
                <FontString inherits="GameFontNormal" justifyH="RIGHT"/>
            </ScrollingMessageFrame>
        </Ui>
        "#,
    );

    ctx.assert_lua_str(
        r#"
        return (function()
            local chat = CreateFrame("ScrollingMessageFrame", "OwnTextChat", UIParent, "OwnTextChatTemplate")
            local errorsPath, errorsSize = OwnTextErrors:GetFont()
            local fontPath, fontSize = GameFontNormal:GetFont()
            return table.concat({
                OwnTextErrors:GetJustifyH(),
                chat:GetJustifyH(),
                tostring(errorsPath == fontPath and errorsSize == fontSize),
                tostring(OwnTextErrors:GetRegions() == nil),
            }, "|")
        end)()
        "#,
        "LEFT|RIGHT|true|true",
    );
}

#[test]
fn message_frame_takes_justification_from_its_font_until_a_setter() {
    let ctx = load_test_xml(
        "message-frame-font-justification",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Font name="OwnTextRightBottomFont" font="Fonts\FRIZQT__.TTF" justifyH="RIGHT" justifyV="BOTTOM" virtual="true">
                <FontHeight val="12"/>
            </Font>
            <Font name="OwnTextLeftFont" font="Fonts\FRIZQT__.TTF" justifyH="LEFT" virtual="true">
                <FontHeight val="12"/>
            </Font>
            <MessageFrame name="OwnTextJustified" parent="UIParent">
                <FontString inherits="OwnTextRightBottomFont"/>
            </MessageFrame>
        </Ui>
        "#,
    );

    ctx.assert_lua_str(
        r#"
        return (function()
            local f = OwnTextJustified
            local out = { f:GetJustifyH(), f:GetJustifyV() }
            f:SetFontObject(OwnTextLeftFont)
            table.insert(out, f:GetJustifyH())
            -- The same value: the setter still ends inheritance, for both.
            f:SetJustifyH("LEFT")
            local v = f:GetJustifyV()
            f:SetFontObject(OwnTextRightBottomFont)
            table.insert(out, f:GetJustifyH())
            table.insert(out, tostring(f:GetJustifyV() == v))
            return table.concat(out, "|")
        end)()
        "#,
        "RIGHT|BOTTOM|LEFT|LEFT|true",
    );
}

#[test]
fn message_frame_font_string_element_configures_the_line_font() {
    let ctx = load_test_xml(
        "message-frame-font-string-style",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <ScrollingMessageFrame name="OwnTextStyled" parent="UIParent">
                <FontString inherits="GameFontNormal" spacing="3" indented="true" outline="THICK" monochrome="true">
                    <FontHeight val="17"/>
                    <Color r="0" g="1" b="0"/>
                    <Shadow>
                        <Offset><AbsDimension x="2" y="-3"/></Offset>
                        <Color r="1" g="0" b="0"/>
                    </Shadow>
                </FontString>
            </ScrollingMessageFrame>
            <MessageFrame name="OwnTextFontFile" parent="UIParent">
                <FontString font="Fonts\ARIALN.TTF">
                    <FontHeight val="19"/>
                </FontString>
            </MessageFrame>
        </Ui>
        "#,
    );

    ctx.assert_lua_str(
        r#"
        return (function()
            local styled, file = OwnTextStyled, OwnTextFontFile
            local _, height, flags = styled:GetFont()
            local x, y = styled:GetShadowOffset()
            local r, g = styled:GetShadowColor()
            local path, size = file:GetFont()
            return table.concat({
                tostring(height),
                tostring(styled:GetSpacing()),
                tostring(styled:GetIndentedWordWrap()),
                x .. "," .. y .. "," .. r .. "," .. g,
                tostring(path:upper():find("ARIALN") ~= nil),
                tostring(size),
                tostring(flags:find("THICKOUTLINE") ~= nil and flags:find("MONOCHROME") ~= nil),
            }, "|")
        end)()
        "#,
        "17|3|true|2,-3,1,0|true|19|true",
    );
}

#[test]
fn xml_spacing_and_indented_configure_font_objects_and_font_strings() {
    let ctx = load_test_xml(
        "xml-font-spacing-indented",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Font name="LineStyleSpacedFont" font="Fonts\FRIZQT__.TTF" spacing="2" virtual="true"/>
            <Font name="LineStyleChildFont" inherits="LineStyleSpacedFont" virtual="true"/>
            <Font name="LineStyleOverrideFont" inherits="LineStyleSpacedFont" spacing="4" virtual="true"/>
            <FontFamily name="LineStyleFamily" virtual="true">
                <Member alphabet="roman">
                    <Font font="Fonts\FRIZQT__.TTF" height="12" spacing="1"/>
                </Member>
            </FontFamily>
            <FontString name="LineStyleTemplate" spacing="3" indented="true" virtual="true"/>
            <Frame name="LineStyleOwner" parent="UIParent">
                <Layers>
                    <Layer level="ARTWORK">
                        <FontString name="LineStyleDirect" spacing="5" indented="true" text="a"/>
                        <FontString name="LineStyleInherited" inherits="LineStyleTemplate" text="a"/>
                        <FontString name="LineStyleFromFont" inherits="LineStyleOverrideFont" text="a"/>
                        <FontString name="LineStyleOverFont" inherits="LineStyleSpacedFont" spacing="6" text="a"/>
                    </Layer>
                </Layers>
            </Frame>
        </Ui>
        "#,
    );

    ctx.assert_lua_str(
        r#"
        return (function()
            local out = {}
            for _, object in ipairs({ LineStyleSpacedFont, LineStyleChildFont,
                LineStyleOverrideFont, LineStyleFamily }) do
                table.insert(out, tostring(object:GetSpacing()))
            end
            local created = LineStyleOwner:CreateFontString(nil, "ARTWORK", "LineStyleTemplate")
            for _, region in ipairs({ LineStyleDirect, LineStyleInherited, created,
                LineStyleFromFont }) do
                table.insert(out, region:GetSpacing() .. "," .. tostring(region:GetIndentedWordWrap()))
            end
            -- The XML attribute stays; a font object spacing is replaced.
            LineStyleOverFont:SetFontObject(LineStyleSpacedFont)
            LineStyleFromFont:SetFontObject(LineStyleSpacedFont)
            table.insert(out, tostring(LineStyleOverFont:GetSpacing()))
            table.insert(out, tostring(LineStyleFromFont:GetSpacing()))
            return table.concat(out, "|")
        end)()
        "#,
        "2|2|4|1|5,true|3,true|3,true|4,false|6|2",
    );
}

#[test]
fn xml_font_height_element_gives_font_objects_their_height() {
    let ctx = load_test_xml(
        "xml-font-height-element",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Font name="ElementHeightFont" font="Fonts\FRIZQT__.TTF" virtual="true">
                <FontHeight><AbsValue val="9"/></FontHeight>
            </Font>
            <Font name="ElementHeightValFont" font="Fonts\FRIZQT__.TTF" virtual="true">
                <FontHeight val="16"/>
            </Font>
            <Font name="ElementHeightChildFont" inherits="ElementHeightFont" virtual="true"/>
            <Font name="ElementHeightOverrideFont" inherits="ElementHeightFont" virtual="true">
                <FontHeight><AbsValue val="20"/></FontHeight>
            </Font>
            <FontFamily name="ElementHeightFamily" virtual="true">
                <Member alphabet="roman">
                    <Font font="Fonts\FRIZQT__.TTF">
                        <FontHeight><AbsValue val="14"/></FontHeight>
                    </Font>
                </Member>
            </FontFamily>
            <Frame name="ElementHeightOwner" parent="UIParent">
                <Layers>
                    <Layer level="ARTWORK">
                        <FontString name="ElementHeightString" inherits="ElementHeightChildFont" text="a"/>
                    </Layer>
                </Layers>
            </Frame>
        </Ui>
        "#,
    );

    ctx.assert_lua_str(
        r#"
        return (function()
            local out = {}
            for _, object in ipairs({ ElementHeightFont, ElementHeightValFont,
                ElementHeightChildFont, ElementHeightOverrideFont, ElementHeightFamily,
                ElementHeightString }) do
                local _, height = object:GetFont()
                table.insert(out, tostring(height))
            end
            return table.concat(out, "|")
        end)()
        "#,
        "9|16|9|20|14|9",
    );
}

#[test]
fn virtual_font_string_templates_give_word_wrap_and_max_lines() {
    let ctx = load_test_xml(
        "virtual-fontstring-wrapping",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <FontString name="OneLineTemplate" wordwrap="false" maxLines="1" virtual="true"/>
            <FontString name="OneLineChildTemplate" inherits="OneLineTemplate" virtual="true"/>
            <Frame name="WrapOwner" parent="UIParent">
                <Layers>
                    <Layer level="ARTWORK">
                        <FontString name="WrapInherited" inherits="OneLineChildTemplate"/>
                        <FontString name="WrapOverridden" inherits="OneLineTemplate" wordwrap="true" maxLines="3"/>
                    </Layer>
                </Layers>
            </Frame>
        </Ui>
        "#,
    );

    ctx.assert_lua_str(
        r#"
        return (function()
            local runtime = WrapOwner:CreateFontString(nil, "ARTWORK", "OneLineTemplate")
            local out = {}
            for _, text in ipairs({ WrapInherited, WrapOverridden, runtime }) do
                table.insert(out, tostring(text:CanWordWrap()) .. ":" .. text:GetMaxLines())
            end
            return table.concat(out, "|")
        end)()
        "#,
        "false:1|true:3|false:1",
    );
}

/// XML says `NORMAL` and `THICK`; `GetFont` and the renderer's outline use the
/// script flags.
#[test]
fn xml_outline_and_monochrome_reach_get_font_and_the_drawn_outline() {
    let ctx = load_test_xml(
        "xml-font-outline",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Font name="OutlineNormalFont" font="Fonts\FRIZQT__.TTF" outline="NORMAL" virtual="true"/>
            <Font name="OutlineThickMonoFont" font="Fonts\FRIZQT__.TTF" outline="THICK" monochrome="true" virtual="true"/>
            <Font name="OutlineChildFont" inherits="OutlineThickMonoFont" virtual="true"/>
            <Font name="OutlineNoneFont" inherits="OutlineThickMonoFont" outline="NONE" virtual="true"/>
            <FontFamily name="OutlineFamily" virtual="true">
                <Member alphabet="roman">
                    <Font font="Fonts\FRIZQT__.TTF" outline="THICK"/>
                </Member>
            </FontFamily>
            <FontString name="OutlineTemplate" inherits="OutlineNoneFont" outline="THICK" virtual="true"/>
            <Frame name="OutlineOwner" parent="UIParent">
                <Layers>
                    <Layer level="ARTWORK">
                        <FontString name="OutlineInherited" inherits="OutlineChildFont" text="a"/>
                        <FontString name="OutlineOwn" inherits="OutlineNoneFont" outline="NORMAL" text="a"/>
                        <FontString name="OutlineFromTemplate" inherits="OutlineTemplate" text="a"/>
                        <FontString name="OutlineFromFamily" inherits="OutlineFamily" text="a"/>
                    </Layer>
                </Layers>
            </Frame>
        </Ui>
        "#,
    );

    ctx.assert_lua_str(
        r#"
        return (function()
            OutlineOwner:CreateFontString("OutlineRuntime", "ARTWORK", "OutlineTemplate")
            local out = {}
            for _, object in ipairs({ OutlineNormalFont, OutlineThickMonoFont, OutlineChildFont,
                OutlineNoneFont, OutlineFamily, OutlineInherited, OutlineOwn,
                OutlineFromTemplate, OutlineRuntime, OutlineFromFamily }) do
                local _, _, flags = object:GetFont()
                table.insert(out, flags)
            end
            return table.concat(out, "|")
        end)()
        "#,
        "OUTLINE|THICKOUTLINE, MONOCHROME|THICKOUTLINE, MONOCHROME||THICKOUTLINE|\
         THICKOUTLINE, MONOCHROME|OUTLINE|THICKOUTLINE|THICKOUTLINE|THICKOUTLINE",
    );

    let state = ctx.env.state().borrow();
    let drawn = |name: &str| state.widgets.get_by_name(name).unwrap().font_outline;
    use crate::widget::TextOutline;
    assert_eq!(drawn("OutlineInherited"), TextOutline::ThickOutline);
    assert_eq!(drawn("OutlineOwn"), TextOutline::Outline);
    assert_eq!(drawn("OutlineFromTemplate"), TextOutline::ThickOutline);
    assert_eq!(drawn("OutlineFromFamily"), TextOutline::ThickOutline);
}

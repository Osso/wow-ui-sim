//! XML `bytes` of a FontString (`docs/specs/fontstring-text-limits.md`).

use super::*;

fn load_limited_texts() -> TestCtx {
    load_test_xml(
        "xml-font-string-bytes",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <FontString name="EightBytesTemplate" bytes="8" virtual="true"/>
            <Frame name="BytesOwner" parent="UIParent">
                <Layers>
                    <Layer level="ARTWORK">
                        <FontString name="OwnBytes" bytes="8"/>
                        <FontString name="ZeroBytes" inherits="EightBytesTemplate" bytes="0"/>
                        <FontString name="TemplateBytes" inherits="EightBytesTemplate" text="0123456789"/>
                        <FontString name="SameBytes" inherits="EightBytesTemplate" bytes="8" text="0123456789"/>
                        <FontString name="NewBytes" bytes="8" text="0123456789"/>
                    </Layer>
                </Layers>
            </Frame>
        </Ui>
        "#,
    )
}

#[test]
fn a_font_string_keeps_one_byte_less_than_its_xml_limit() {
    load_limited_texts().assert_lua_str(
        r#"
        return (function()
            local runtime = BytesOwner:CreateFontString(nil, "ARTWORK", "EightBytesTemplate")
            local out = {}
            for _, text in ipairs({ OwnBytes, runtime, ZeroBytes }) do
                text:SetText("0123456789")
                table.insert(out, text:GetText())
                text:SetFormattedText("%s", "abcdefghij")
                table.insert(out, text:GetText())
            end
            return table.concat(out, "|")
        end)()
        "#,
        "0123456|abcdefg|0123456|abcdefg|0123456789|abcdefghij",
    );
}

#[test]
fn a_new_xml_limit_empties_the_text_of_its_element() {
    load_limited_texts().assert_lua_str(
        r#"
        return (TemplateBytes:GetText() or "") .. "|" .. (SameBytes:GetText() or "")
            .. "|" .. (NewBytes:GetText() or "")
        "#,
        "0123456|0123456|",
    );
}

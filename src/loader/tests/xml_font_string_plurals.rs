//! `|4` codes in XML text (`docs/specs/plural-words.md`).

use super::*;

#[test]
fn xml_text_and_the_byte_limit_use_the_chosen_word() {
    load_test_xml(
        "xml-font-string-plurals",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="PluralOwner" parent="UIParent">
                <Layers>
                    <Layer level="ARTWORK">
                        <FontString name="PluralXmlText" text="2 |4day:days; left"/>
                        <FontString name="PluralLimit" bytes="8"/>
                    </Layer>
                </Layers>
            </Frame>
        </Ui>
        "#,
    )
    .assert_lua_str(
        r#"
        return (function()
            PluralLimit:SetText("10 |4long word:day;")
            return PluralXmlText:GetText() .. "|" .. PluralLimit:GetText()
        end)()
        "#,
        "2 days left|10 day",
    );
}

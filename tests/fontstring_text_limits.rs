//! The byte limits of FontString text (`docs/specs/fontstring-text-limits.md`).

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec("LimitText = UIParent:CreateFontString(nil, 'ARTWORK', 'GameFontNormal')")
        .expect("create the FontString");
    env
}

#[test]
fn the_field_size_is_a_constant_of_font_strings() {
    env()
        .exec(
            r#"
            assert(LimitText:GetFieldSize() == 8191)
            LimitText:SetText(string.rep("a", 9000))
            assert(LimitText:GetFieldSize() == 8191)
            assert(#LimitText:GetText() == 9000, "the field size does not cut the text")
            assert(not UIParent.GetFieldSize and not CreateFrame("Button").GetFieldSize)
            assert(not CreateFrame("EditBox").GetFieldSize)
            "#,
        )
        .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn set_text_cuts_only_a_text_of_more_than_30000_bytes() {
    env()
        .exec(
            r#"
            LimitText:SetText(string.rep("a", 30000))
            assert(#LimitText:GetText() == 30000)
            LimitText:SetText(string.rep("a", 30001))
            assert(#LimitText:GetText() == 29997)
            "#,
        )
        .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn set_formatted_text_keeps_4095_bytes() {
    env()
        .exec(
            r#"
            LimitText:SetFormattedText("%s", string.rep("a", 4095))
            assert(#LimitText:GetText() == 4095)
            for _ = 1, 2 do
                LimitText:SetFormattedText("x%s", string.rep("a", 4095))
                assert(LimitText:GetText() == "x" .. string.rep("a", 4094))
            end
            "#,
        )
        .unwrap();
}

/// The known difference: the client keeps the first byte of the last character.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_cut_drops_a_character_that_does_not_fit() {
    env()
        .exec(
            r#"
            LimitText:SetFormattedText("%s", string.rep("a", 4094) .. "\195\169")
            assert(LimitText:GetText() == string.rep("a", 4094))
            "#,
        )
        .unwrap();
}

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

//! Explicit FontString properties against the linked Font (issue #89, item 52).

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        Text = UIParent:CreateFontString()
        Linked = CreateFont("Issue89LinkedFont")
        Linked:SetFont("Fonts\\FRIZQT__.TTF", 20, "")
        Linked:SetJustifyH("CENTER")
        Linked:SetJustifyV("BOTTOM")
        Linked:SetTextColor(0.25, 0.5, 0.75, 1)
        Linked:SetShadowColor(0.5, 0.25, 0, 1)
        Linked:SetShadowOffset(3, -3)
        Linked:SetSpacing(6)
        Linked:SetIndentedWordWrap(true)
        function State()
            local r, g, b = Text:GetTextColor()
            local sr = Text:GetShadowColor()
            local _, height = Text:GetFont()
            return string.format("%d %s %s %.2f %.2f %d %d %s", height + 0.5,
                Text:GetJustifyH(), Text:GetJustifyV(), r, sr,
                (Text:GetShadowOffset()), Text:GetSpacing(),
                tostring(Text:GetIndentedWordWrap()))
        end
        "#,
    )
    .unwrap();
    env
}

fn state_after(env: &WowLuaEnv, script: &str) -> String {
    env.exec(script).unwrap();
    env.eval("return State()").unwrap()
}

#[test]
fn a_font_supplies_every_property_that_is_not_explicit() {
    let state = state_after(&env(), "Text:SetFontObject(Linked)");
    assert_eq!(state, "20 CENTER BOTTOM 0.25 0.50 3 6 true");
}

#[test]
fn each_setter_keeps_only_its_own_property() {
    for (setter, expected) in [
        (
            r#"Text:SetFont("Fonts\\FRIZQT__.TTF", 11, "")"#,
            "11 CENTER BOTTOM 0.25 0.50 3 6 true",
        ),
        (
            r#"Text:SetJustifyH("LEFT")"#,
            "20 LEFT BOTTOM 0.25 0.50 3 6 true",
        ),
        (
            r#"Text:SetJustifyV("TOP")"#,
            "20 CENTER TOP 0.25 0.50 3 6 true",
        ),
        (
            "Text:SetTextColor(1, 0, 0)",
            "20 CENTER BOTTOM 1.00 0.50 3 6 true",
        ),
        ("Text:SetSpacing(2)", "20 CENTER BOTTOM 0.25 0.50 3 2 true"),
        (
            "Text:SetIndentedWordWrap(false)",
            "20 CENTER BOTTOM 0.25 0.50 3 6 false",
        ),
    ] {
        let state = state_after(&env(), &format!("{setter} Text:SetFontObject(Linked)"));
        assert_eq!(state, expected, "{setter}");
    }
}

#[test]
fn a_vertex_color_makes_the_color_explicit() {
    let state = state_after(
        &env(),
        "Text:SetVertexColor(0.5, 0.5, 0.5) Text:SetFontObject(Linked)",
    );
    assert_eq!(state, "20 CENTER BOTTOM 0.50 0.50 3 6 true");
}

#[test]
fn shadow_colour_and_offset_share_one_group() {
    let state = state_after(
        &env(),
        "Text:SetShadowOffset(1, -1) Text:SetFontObject(Linked)",
    );
    assert_eq!(state, "20 CENTER BOTTOM 0.25 0.00 1 6 true");
}

#[test]
fn a_font_change_updates_linked_text_except_explicit_properties() {
    let state = state_after(
        &env(),
        r#"Text:SetFontObject(Linked) Text:SetJustifyH("RIGHT")
        Linked:SetJustifyH("LEFT") Linked:SetJustifyV("TOP")
        Linked:SetTextColor(0.75, 0, 0) Linked:SetSpacing(9)"#,
    );
    assert_eq!(state, "20 RIGHT TOP 0.75 0.50 3 9 true");
}

#[test]
fn nil_unlinks_and_keeps_values_and_explicit_properties() {
    let env = env();
    let state = state_after(
        &env,
        r#"Text:SetJustifyH("RIGHT") Text:SetFontObject(Linked)
        Text:SetFontObject(nil) Linked:SetSpacing(9)"#,
    );
    assert_eq!(state, "20 RIGHT BOTTOM 0.25 0.50 3 6 true");
    assert!(
        env.eval::<bool>("return Text:GetFontObject() == nil")
            .unwrap()
    );
    let state = state_after(&env, "Text:SetFontObject(Linked)");
    assert_eq!(state, "20 RIGHT BOTTOM 0.25 0.50 3 9 true");
}

#[test]
fn indented_word_wrap_converts_its_argument() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local text = UIParent:CreateFontString(nil, "ARTWORK", "GameFontNormal")
        for _, value in ipairs({ 1, "x", true }) do
            text:SetIndentedWordWrap(false)
            text:SetIndentedWordWrap(value)
            assert(text:GetIndentedWordWrap(), tostring(value))
        end
        text:SetIndentedWordWrap(nil)
        assert(not text:GetIndentedWordWrap())
        "#,
    )
    .unwrap();
}

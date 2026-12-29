//! Where a `|4singular:plural;` code becomes its word (`docs/specs/plural-words.md`).

use wow_ui_sim::lua_api::WowLuaEnv;

fn run(script: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(script).unwrap();
    env
}

#[test]
fn a_font_string_stores_the_word() {
    run(r#"
        local text = UIParent:CreateFontString(nil, "ARTWORK", "GameFontNormal")
        text:SetText("1 |4day:days; left")
        assert(text:GetText() == "1 day left", text:GetText())
        for _ = 1, 2 do
            text:SetFormattedText("%d |4day:days; left", 2)
            assert(text:GetText() == "2 days left", text:GetText())
        end
    "#);
}

#[test]
fn a_button_stores_the_word() {
    run(r#"
        local button = CreateFrame("Button", nil, UIParent)
        button:SetNormalFontObject("GameFontNormal")
        button:SetText("2 |4day:days;")
        assert(button:GetText() == "2 days", button:GetText())
        assert(button:GetFontString():GetText() == "2 days")
        button:SetFormattedText("%d |4day:days;", 1)
        assert(button:GetText() == "1 day", button:GetText())
    "#);
}

#[test]
fn an_edit_box_keeps_the_code() {
    run(r#"
        local box = CreateFrame("EditBox", nil, UIParent)
        box:SetFontObject("GameFontNormal")
        box:SetText("2 |4day:days;")
        assert(box:GetText() == "2 |4day:days;", box:GetText())
    "#);
}

#[test]
fn simple_html_takes_the_number_of_the_same_block() {
    run(r#"
        local html = CreateFrame("SimpleHTML", nil, UIParent)
        html:SetText("<html><body><p>1 |4day:days;</p><p>|4day:days;</p></body></html>")
        local data = html:GetTextData()
        assert(data[1].text == "1 day", data[1].text)
        assert(data[2].text == "days", data[2].text)
    "#);
}

#[test]
fn tooltip_rows_store_the_word() {
    let env = run(r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetText("1 |4day:days;")
        GameTooltip:AddLine("2 |cffff0000|4day:days;|r")
        GameTooltip:AddDoubleLine("3 |4day:days;", "1 |4hour:hours;")
        local function row(side, index) return GameTooltip["Get" .. side .. "Line"](GameTooltip, index):GetText() end
        assert(row("Left", 1) == "1 day", row("Left", 1))
        assert(row("Left", 2) == "2 |cffff0000days|r", row("Left", 2))
        assert(row("Left", 3) == "3 days", row("Left", 3))
        assert(row("Right", 3) == "1 hour", row("Right", 3))
    "#);
    let sim = env.state().borrow();
    let id = sim.widgets.get_id_by_name("GameTooltipTextLeft2").unwrap();
    let pieces = &sim.widgets.get(id).unwrap().text_segments;
    let drawn: String = pieces.iter().map(|piece| piece.text.as_str()).collect();
    assert_eq!(
        drawn, "2 days",
        "the colored pieces have the word of the row"
    );
}

#[test]
fn a_stored_message_keeps_the_code() {
    let env = run(r#"
        CreateFrame("MessageFrame", "PluralMessages", UIParent):AddMessage("2 |4day:days;")
    "#);
    // Wrath shows a new message at the next update.
    env.fire_on_update(0.0).unwrap();
    let sim = env.state().borrow();
    let id = sim.widgets.get_id_by_name("PluralMessages").unwrap();
    assert_eq!(sim.message_frames[&id].messages[0].text, "2 |4day:days;");
}

/// The comparison of `SetText` reads the replaced text.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn the_same_raw_text_again_causes_no_layout() {
    let env = run(r#"
        PluralText = UIParent:CreateFontString("PluralText", "ARTWORK", "GameFontNormal")
        PluralText:SetPoint("CENTER")
        PluralText:SetText("2 |4day:days;")
        PluralText:GetRect()
    "#);
    let is_dirty = || {
        let sim = env.state().borrow();
        let id = sim.widgets.get_id_by_name("PluralText").unwrap();
        sim.widgets.is_rect_dirty_self(id)
    };
    assert!(!is_dirty(), "GetRect finishes the layout");
    env.exec("PluralText:SetText('2 |4day:days;')").unwrap();
    assert!(!is_dirty(), "the same text");
    env.exec("PluralText:SetFormattedText('%d |4day:days;', 2)")
        .unwrap();
    assert!(!is_dirty(), "the same formatted text");
    env.exec("PluralText:SetText('1 |4day:days;')").unwrap();
    assert!(is_dirty(), "another text");
}

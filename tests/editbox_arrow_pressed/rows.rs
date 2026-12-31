//! Up and Down in a multi-line EditBox (clean-room answer 636).

use wow_ui_sim::lua_api::WowLuaEnv;

/// A box with room for seven letters `a` in a row.
fn multi_line_box(text: &str) -> WowLuaEnv {
    let env = crate::common::new_headless_cursor_env();
    env.exec(&format!(
        r#"
        local ruler = CreateFrame("Frame", nil, UIParent):CreateFontString()
        assert(ruler:SetFont('Fonts\\FRIZQT__.TTF', 20))
        ruler:SetText("aaaaaaa")
        Box = CreateFrame("EditBox", nil, UIParent)
        Box:SetMultiLine(true)
        Box:SetFont('Fonts\\FRIZQT__.TTF', 20)
        Box:SetTextInsets(5, 5, 5, 5)
        Box:SetPoint("TOPLEFT")
        Box:SetSize(ruler:GetStringWidth() + 12 / Box:GetEffectiveScale(), 200)
        Box:SetText("{text}")
        Box:SetFocus()
        Box:SetScript("OnCursorChanged", function(_, x, y) CaretX, CaretY = x, y end)
        "#
    ))
    .expect("make the box");
    env.fire_on_update(0.016).expect("lay out the box");
    env
}

fn press(env: &WowLuaEnv, start: i32, keys: &[(&str, i32)]) {
    env.exec(&format!("Box:SetCursorPosition({start})"))
        .unwrap();
    for &(key, place) in keys {
        env.send_key_press(key, None).unwrap();
        let cursor: i32 = env.eval("return Box:GetCursorPosition()").unwrap();
        assert_eq!(cursor, place, "{key} from {start}");
    }
}

#[test]
fn a_shorter_line_moves_the_column() {
    let env = multi_line_box("aaaaaa\\naa\\naaaaaa");
    press(&env, 5, &[("DOWN", 9), ("DOWN", 12), ("UP", 9), ("UP", 2)]);
    press(&env, 5, &[("UP", 5), ("ALT-DOWN", 9)]);
    press(&env, 13, &[("DOWN", 13)]);
}

#[test]
fn a_wrapped_row_is_a_row_of_its_own() {
    let env = multi_line_box("aaaaa aa aaaaa");
    press(
        &env,
        2,
        &[("DOWN", 8), ("DOWN", 11), ("DOWN", 11), ("UP", 8)],
    );
    // The last place of the second row is before its space, not at the start of the third.
    press(&env, 5, &[("DOWN", 8), ("DOWN", 11)]);
}

#[test]
fn the_caret_at_a_wrap_stands_on_the_next_row() {
    let env = multi_line_box("aaaaa aa aaaaa");
    env.exec("Box:SetCursorPosition(0)").unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec("StartX, StartY = CaretX, CaretY; Box:SetCursorPosition(6)")
        .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec("assert(CaretX == StartX and CaretY < StartY, CaretX .. ' ' .. CaretY)")
        .unwrap();
}

#[test]
fn a_color_code_is_no_column() {
    let env = multi_line_box("aaaa\\n|cffff0000aaaa|r");
    press(&env, 2, &[("DOWN", 17), ("UP", 2)]);
}

#[test]
fn a_move_clears_the_selection_unless_shift_is_down() {
    let env = multi_line_box("aaaa\\naaaa");
    env.exec("Box:SetCursorPosition(2); Box:HighlightText(0, 2)")
        .unwrap();
    env.send_key_press("SHIFT-UP", None).unwrap();
    env.exec("Box:Insert('b'); assert(Box:GetText() == 'baa\\naaaa', Box:GetText())")
        .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec("Box:SetCursorPosition(1); Box:HighlightText(0, 1)")
        .unwrap();
    env.send_key_press("UP", None).unwrap();
    env.exec("Box:Insert('c'); assert(Box:GetText() == 'bcaa\\naaaa', Box:GetText())")
        .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_multi_line_box_sends_no_arrow_script_for_up_and_down() {
    let env = multi_line_box("aaaa\\naaaa");
    env.exec(
        r#"
        Keys = ""
        Box:SetScript("OnArrowPressed", function(_, key) Keys = Keys .. key .. " " end)
        "#,
    )
    .unwrap();
    press(&env, 2, &[("DOWN", 7), ("LEFT", 6), ("UP", 1)]);
    env.exec("assert(Keys == 'LEFT ', Keys); Box:SetAltArrowKeyMode(true)")
        .unwrap();
    press(&env, 2, &[("DOWN", 2), ("ALT-DOWN", 7)]);
}

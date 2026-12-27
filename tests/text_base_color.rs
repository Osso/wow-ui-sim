//! A `|c` escape colors the glyphs after it and leaves the color of its FontString
//! alone (docs/specs/colour-markup.md).

use wow_ui_sim::lua_api::WowLuaEnv;

const HAS_BASE_COLOR: &str = r#"
    function AssertBaseColor(region, step)
        local expected = { 0.2, 0.4, 0.6, 0.8 }
        for index, value in ipairs({ region:GetTextColor() }) do
            assert(math.abs(value - expected[index]) < 0.001, step .. ": " .. index .. " = " .. value)
        end
    end
"#;

#[test]
fn a_leading_color_escape_leaves_the_color_of_a_font_string() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(HAS_BASE_COLOR).unwrap();
    env.exec(
        r#"
        local text = UIParent:CreateFontString(nil, "ARTWORK", "GameFontNormal")
        text:SetTextColor(0.2, 0.4, 0.6, 0.8)
        text:SetText("|cffff0000Red|r plain")
        AssertBaseColor(text, "after the escape")
        text:SetFormattedText("|cff00ff00%s", "green")
        AssertBaseColor(text, "after a formatted text")
        text:SetText("plain")
        AssertBaseColor(text, "after a plain text")
        "#,
    )
    .unwrap();
}

#[test]
fn a_leading_color_escape_leaves_the_color_of_a_button_text_and_an_edit_box() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(HAS_BASE_COLOR).unwrap();
    env.exec(
        r#"
        local button = CreateFrame("Button", nil, UIParent)
        button:SetText("plain")
        local edit = CreateFrame("EditBox", nil, UIParent)
        edit:SetAutoFocus(false)
        for _, case in ipairs({ { button, button:GetFontString() }, { edit, edit } }) do
            local owner, colored = case[1], case[2]
            colored:SetTextColor(0.2, 0.4, 0.6, 0.8)
            owner:SetText("|cffff0000Red|r plain")
            AssertBaseColor(colored, owner:GetObjectType() .. " after the escape")
            owner:SetText("plain")
            AssertBaseColor(colored, owner:GetObjectType() .. " after a plain text")
        end
        "#,
    )
    .unwrap();
}

/// The pieces of a row; a piece without an escape has no color of its own.
type Segments = Vec<(String, Option<[u8; 3]>)>;

fn first_line(env: &WowLuaEnv) -> (Segments, Segments) {
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let line = &state.tooltips.get(&id).unwrap().lines[0];
    let [left, right] = [&line.left_segments, &line.right_segments].map(|segments| {
        segments
            .iter()
            .map(|segment| {
                let rgb = segment.color.map(|color| {
                    [color.r, color.g, color.b].map(|channel| (channel * 255.0).round() as u8)
                });
                (segment.text.clone(), rgb)
            })
            .collect()
    });
    (left, right)
}

fn parts(middle: &str, color: [u8; 3]) -> Segments {
    vec![
        ("a ".into(), None),
        (middle.into(), Some(color)),
        (" end".into(), None),
    ]
}

#[test]
fn a_tooltip_line_without_processing_data_colors_the_escape_in_its_middle() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        GameTooltip:ClearLines()
        GameTooltip:AddLine("a |cff00ff00green|r end", 0.2, 0.4, 0.6)
        "#,
    )
    .unwrap();
    assert_eq!(first_line(&env), (parts("green", [0, 255, 0]), Vec::new()));
    env.exec(
        r#"
        GameTooltip:ClearLines()
        GameTooltip:AddDoubleLine("a |cff00ff00green|r end", "a |cffff0000red|r end",
            0.2, 0.4, 0.6, 0.2, 0.4, 0.6)
        "#,
    )
    .unwrap();
    assert_eq!(
        first_line(&env),
        (parts("green", [0, 255, 0]), parts("red", [255, 0, 0]))
    );
    env.exec(r#"GameTooltip:SetText("a |cff00ff00green|r end", 0.2, 0.4, 0.6)"#)
        .unwrap();
    assert_eq!(first_line(&env), (parts("green", [0, 255, 0]), Vec::new()));
    env.exec(r#"GameTooltip:ClearLines(); GameTooltip:AddLine("no escape", 0.2, 0.4, 0.6)"#)
        .unwrap();
    assert_eq!(first_line(&env), (Vec::new(), Vec::new()));
}

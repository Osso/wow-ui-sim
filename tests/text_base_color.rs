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

/// VERIFIED (clean room answer 529) for Retail, Mists and Forever: `SetTextColor` and
/// `SetVertexColor` write one color, and both getters read it.
#[test]
fn text_color_and_vertex_color_of_a_font_string_are_one_color() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local text = UIParent:CreateFontString(nil, "ARTWORK", "GameFontNormal")
        local function check(step, ...)
            for _, getter in ipairs({ "GetTextColor", "GetVertexColor" }) do
                local color = { text[getter](text) }
                for index, value in ipairs({ ... }) do
                    assert(math.abs(color[index] - value) < 0.001,
                        step .. ": " .. getter .. " " .. index .. " = " .. color[index])
                end
            end
        end
        text:SetTextColor(0.2, 0.4, 0.6, 0.8)
        check("text color", 0.2, 0.4, 0.6, 0.8)
        text:SetVertexColor(0.5, 0.25, 0.75)
        check("vertex color last, alpha kept", 0.5, 0.25, 0.75, 0.8)
        text:SetVertexColor(1, 1, 1, 0)
        check("vertex color with alpha 0", 1, 1, 1, 0)
        text:SetTextColor(0.1, 0.3, 0.5, 0.4)
        check("text color last", 0.1, 0.3, 0.5, 0.4)
        text:SetTextColor(1, 0, 0, 0)
        check("text color with alpha 0", 1, 0, 0, 0)
        "#,
    )
    .unwrap();
}

#[test]
fn a_font_string_without_a_color_is_white() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        for _, getter in ipairs({ "GetTextColor", "GetVertexColor" }) do
            local text = UIParent:CreateFontString()
            local r, g, b, a = text[getter](text)
            assert(r == 1 and g == 1 and b == 1 and a == 1, getter .. ": not white")
            text:SetVertexColor(0, 0, 1)
            assert(select(4, text[getter](text)) == 1, getter .. ": the first color has alpha 1")
        end
        "#,
    )
    .unwrap();
}

/// On Wrath a missing alpha is 1 (docs/specs/wrath-region-text-contracts.md, T8).
#[cfg(not(feature = "client-wrath"))]
#[test]
fn set_text_color_without_alpha_keeps_the_alpha_of_a_font_string() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(HAS_BASE_COLOR).unwrap();
    env.exec(
        r#"
        local text = UIParent:CreateFontString(nil, "ARTWORK", "GameFontNormal")
        text:SetTextColor(1, 1, 1, 0.8)
        text:SetTextColor(0.2, 0.4, 0.6)
        AssertBaseColor(text, "without alpha")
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

//! The row FontString is the one source of the text and color of a tooltip row
//! (docs/specs/tooltip-named-rows.md).

use wow_ui_sim::lua_api::WowLuaEnv;

fn env_with(script: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    env.exec(
        r#"
        for _, name in ipairs({ "RowSource", "RowTarget" }) do
            CreateFrame("GameTooltip", name, UIParent):SetOwner(UIParent, "ANCHOR_NONE")
        end
        "#,
    )
    .unwrap();
    env.exec(script).unwrap();
    env
}

/// Wrath has no `GetLeftLine`.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn reading_a_row_keeps_the_color_and_text_that_lua_gave_it() {
    env_with(
        r#"
        RowSource:AddLine("first", 1, 0, 0)
        local row = RowSource:GetLeftLine(1)
        row:SetTextColor(0, 0, 1)
        row:SetText("second")
        assert(RowSource:GetLeftLine(1) == row)
        local r, g, b = row:GetTextColor()
        assert(r == 0 and g == 0 and b == 1, "color " .. r .. " " .. g .. " " .. b)
        assert(row:GetText() == "second", row:GetText())
        "#,
    );
}

#[test]
fn a_row_without_right_text_empties_the_old_right_font_string() {
    env_with(
        r#"
        RowSource:AddDoubleLine("left", "right")
        assert(RowSourceTextRight1:GetText() == "right")
        RowSource:ClearLines()
        RowSource:AddLine("alone")
        assert(not RowSourceTextRight1:GetText(), RowSourceTextRight1:GetText())
        "#,
    );
}

#[test]
fn a_copied_tooltip_shows_the_present_rows_in_its_own_font_strings() {
    let env = env_with(
        r#"
        RowSource:AddLine("first", 1, 0, 0)
        RowSourceTextLeft1:SetText("second")
        RowSourceTextLeft1:SetTextColor(0, 0, 1)
        RowTarget:AddLine("old", 0, 1, 0)
        RowTarget:CopyTooltip(RowSource)
        local r, g, b = RowTargetTextLeft1:GetTextColor()
        assert(RowTargetTextLeft1:GetText() == "second", RowTargetTextLeft1:GetText())
        assert(r == 0 and g == 0 and b == 1, "color " .. r .. " " .. g .. " " .. b)
        "#,
    );
    let state = env.state().borrow();
    let ids = ["RowSource", "RowTarget"].map(|name| {
        let id = state.widgets.get_id_by_name(name).unwrap();
        state.tooltips[&id].left_line_ids[0]
    });
    assert_ne!(ids[0], ids[1]);
}

/// No `ClearLines` comes between the two rows.
#[test]
fn a_title_over_a_double_row_empties_the_old_right_font_string() {
    env_with(
        r#"
        RowSource:AddDoubleLine("left", "right")
        assert(RowSourceTextRight1:GetText() == "right")
        RowSource:SetText("alone")
        assert(RowSourceTextLeft1:GetText() == "alone")
        assert(not RowSourceTextRight1:GetText(), RowSourceTextRight1:GetText())
        "#,
    );
}

/// The size follows at the next layout (docs/specs/tooltip-layout-timing.md).
#[test]
fn show_sizes_the_tooltip_to_the_text_that_lua_gave_a_row() {
    env_with(
        r#"
        RowSource:AddLine("short")
        RowSource:Show()
        local before = RowSource:GetWidth()
        RowSourceTextLeft1:SetText("a text that is much longer than the first text")
        RowSource:Show()
        assert(RowSource:GetWidth() > before, before .. " " .. RowSource:GetWidth())
        "#,
    );
}

#[test]
fn append_text_keeps_the_color_and_the_alpha_of_the_row() {
    env_with(
        r#"
        RowSource:AddLine("first")
        RowSourceTextLeft1:SetTextColor(1, 0, 0, 0.5)
        RowSource:AppendText(" second")
        assert(RowSourceTextLeft1:GetText() == "first second", RowSourceTextLeft1:GetText())
        local r, g, b, a = RowSourceTextLeft1:GetTextColor()
        assert(r == 1 and g == 0 and b == 0, "color " .. r .. " " .. g .. " " .. b)
        assert(math.abs(a - 0.5) < 0.01, "alpha " .. a)
        "#,
    );
}

/// VERIFIED on Retail (WM95) and Forever (clean room answer 661, 21).
#[cfg(modern_retail_api)]
#[test]
fn append_text_changes_the_first_row_and_adds_none() {
    env_with(
        r#"
        RowSource:AppendText("no row")
        assert(RowSource:NumLines() == 0)
        RowSource:AddLine("title")
        RowSource:AddDoubleLine("left", "right")
        RowSource:AppendText(" more")
        assert(RowSource:NumLines() == 2)
        assert(RowSourceTextLeft1:GetText() == "title more", RowSourceTextLeft1:GetText())
        assert(RowSourceTextLeft2:GetText() == "left", RowSourceTextLeft2:GetText())
        assert(RowSourceTextRight2:GetText() == "right", RowSourceTextRight2:GetText())
        "#,
    );
}

/// Clean room answer 336: VERIFIED on Retail, PTR, Forever and Mists. `AddLine` writes the
/// color, but only `SetTextColor` makes it the FontString's own.
#[test]
fn a_new_font_object_replaces_the_color_of_add_line_but_not_of_set_text_color() {
    env_with(
        r#"
        local green = CreateFont("RowSourceGreenFont")
        green:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
        green:SetTextColor(0, 1, 0)
        local function assert_color(region, red, green, step)
            local r, g, b = region:GetTextColor()
            assert(r == red and g == green and b == 0, step .. ": " .. r .. " " .. g .. " " .. b)
        end
        RowSource:AddLine("title")
        RowSource:AddLine("first", 1, 0, 0)
        assert_color(RowSourceTextLeft2, 1, 0, "AddLine")
        RowSourceTextLeft2:SetFontObject(green)
        assert_color(RowSourceTextLeft2, 0, 1, "SetFontObject after AddLine")

        RowTarget:AddLine("title")
        RowTarget:AddLine("first")
        RowTargetTextLeft2:SetTextColor(1, 1, 0)
        RowTarget:ClearLines()
        RowTarget:AddLine("title")
        RowTarget:AddLine("second", 1, 0, 0)
        RowTargetTextLeft2:SetFontObject(green)
        assert_color(RowTargetTextLeft2, 1, 0, "SetFontObject after an earlier SetTextColor")
        "#,
    );
}

/// Only Retail, PTR and Forever have secret values.
#[cfg(modern_retail_api)]
#[test]
fn an_emptied_right_font_string_is_not_secret() {
    env_with(
        r#"
        RowSource:AddDoubleLine("left", secretwrap("right"))
        local readable
        local function addon() readable = pcall(RowSourceTextRight1.GetText, RowSourceTextRight1) end
        debug.setobjecttaint(addon, "RowSourceProbe")
        addon()
        assert(not readable, "the secret text is not readable")
        RowSource:SetText("alone")
        addon()
        assert(readable, "the empty FontString is readable")
        "#,
    );
}

#[test]
fn clear_lines_hides_the_rows_and_new_text_shows_them() {
    env_with(
        r#"
        RowSource:AddDoubleLine("left", "right")
        assert(RowSourceTextLeft1:IsShown() and RowSourceTextRight1:IsShown())
        RowSource:ClearLines()
        assert(not RowSourceTextLeft1:IsShown() and not RowSourceTextRight1:IsShown())
        RowSource:AddLine("next")
        assert(RowSourceTextLeft1:IsShown(), "the row has text")
        assert(not RowSourceTextRight1:IsShown(), "the right side has no text")
        "#,
    );
}

/// Clean room answer 336: VERIFIED on Retail, PTR, Forever and Mists, INFERRED on Era and
/// Anniversary. Wrath is unknown.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_row_that_lua_hides_adds_no_height() {
    env_with(
        r#"
        RowSource:AddLine("first")
        RowSource:AddLine("second")
        RowSource:Show()
        local before = RowSource:GetHeight()
        RowSourceTextLeft2:Hide()
        RowSource:Show()
        assert(RowSource:GetHeight() < before, before .. " " .. RowSource:GetHeight())
        "#,
    );
}

const LEFT: &str = "a left text that is longer than the title";
const RIGHT: &str = "a right text that is longer than the title";

/// The widths of `RowSource` after `source` and of `RowTarget` after `target`.
fn widths(source: &str, target: &str) -> (f64, f64) {
    env_with(&format!(
        r#"
        local function width(tip, fill)
            tip:AddLine("title")
            fill(tip)
            tip:Show()
            return tip:GetWidth()
        end
        SourceWidth = width(RowSource, function(tip) {source} end)
        TargetWidth = width(RowTarget, function(tip) {target} end)
        "#
    ))
    .eval("return SourceWidth, TargetWidth")
    .unwrap()
}

/// Clean room answer 336, as for the height: a hidden side adds no width and no space
/// between the columns.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_side_that_lua_hides_adds_no_width() {
    let double = format!("tip:AddDoubleLine('{LEFT}', '{RIGHT}')");
    let hide = |sides: &str| format!("{double} {sides}");
    for (sides, same_as) in [
        (
            "RowSourceTextRight2:Hide()",
            format!("tip:AddLine('{LEFT}')"),
        ),
        (
            "RowSourceTextLeft2:Hide()",
            format!("tip:AddDoubleLine('', '{RIGHT}')"),
        ),
        (
            "RowSourceTextLeft2:Hide() RowSourceTextRight2:Hide()",
            String::new(),
        ),
    ] {
        let (source, target) = widths(&hide(sides), &same_as);
        assert!((source - target).abs() < 0.01, "{sides}: {source} {target}");
        let (_, both) = widths("", &double);
        assert!(source < both, "{sides}: {source} {both}");
    }
}

/// The outer padding: a minimum width counts before it.
#[cfg(not(feature = "client-wrath"))]
fn padding() -> f64 {
    widths("tip:SetMinimumWidth(900)", "").0 - 900.0
}

/// Clean room answer 336: 38.4 between two shown columns. VERIFIED on Retail, PTR, Forever
/// and Mists, INFERRED on Era and Anniversary.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn two_shown_columns_have_the_native_space_between_them() {
    let (left, right) = widths(
        &format!("tip:AddLine('{LEFT}')"),
        &format!("tip:AddDoubleLine('', '{RIGHT}')"),
    );
    let (both, _) = widths(&format!("tip:AddDoubleLine('{LEFT}', '{RIGHT}')"), "");
    let gap = both - left - right + padding();
    assert!((gap - 38.4).abs() < 0.05, "{both} {left} {right}: {gap}");
}

/// Clean room answer 336: a wrapped row counts up to 230.4, and a minimum width is a floor.
/// With the force argument all rows wrap, so a long double row does not widen the tooltip.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_wrapped_row_and_a_minimum_width_have_the_native_width() {
    let padding = padding();
    let long = "a wrapped text that is longer than the wrap width ".repeat(4);
    let wrapped = format!("tip:AddLine('{long}', 1, 1, 1, true)");
    let (free, floor) = widths(&wrapped, &format!("tip:SetMinimumWidth(300) {wrapped}"));
    let content = free - padding;
    assert!(content > 150.0 && content < 230.41, "{content}");
    assert!((floor - padding - 300.0).abs() < 0.05, "{floor}");
    let double = format!("tip:AddDoubleLine('{long}', '{RIGHT}')");
    let (forced, not_forced) = widths(
        &format!("tip:SetMinimumWidth(300, true) {double}"),
        &format!("tip:SetMinimumWidth(300, false) {double}"),
    );
    assert!((forced - padding - 300.0).abs() < 0.05, "{forced}");
    assert!(not_forced > forced + 100.0, "{not_forced} {forced}");
}

/// Clean room answer 471: the row is as wide as its first line with the space at the
/// break. Only these clients fit a wrapped row (answer 337).
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn a_wrapped_row_with_an_icon_has_the_width_of_its_widest_line_and_space() {
    let width = |text: &str, wrap: bool| {
        content_width(&format!(
            "tip:AddLine('{text}', 1, 1, 1, {wrap}) RowSourceTextLeft2:SetShadowOffset(0, 0)"
        ))
    };
    let word = "wwwwwwwwwwww";
    let text = format!("|T133784:16|ta wrapped row with {word}");
    let whole = width(&text, false);
    assert!(whole > WRAP_LIMIT, "{whole}");
    let line = whole - width(word, false);
    let row = width(&text, true);
    assert!((row - line).abs() < 0.05, "{row} {line}");
}

/// Clean room answer 336: the offset belongs to the left text.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_row_that_lua_hides_adds_no_offset() {
    let row = format!("tip:AddLine('{LEFT}', 1, 1, 1, false, 100)");
    let (shown, title) = widths(&row, "");
    assert!(shown > title + 100.0, "{shown} {title}");
    let (hidden, title) = widths(&format!("{row} RowSourceTextLeft2:Hide()"), "");
    assert!((hidden - title).abs() < 0.01, "{hidden} {title}");
}

/// Clean room answer 336: the layout does not read the shown flag of a wrapped row.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_wrapped_row_that_lua_hides_keeps_its_width() {
    env_with(&format!(
        r#"
        RowSource:AddLine("{LEFT}", 1, 1, 1, true)
        RowSource:Show()
        local before = RowSource:GetWidth()
        RowSourceTextLeft1:Hide()
        RowSource:Show()
        local after = RowSource:GetWidth()
        assert(math.abs(after - before) < 0.01, before .. " " .. after)
        "#
    ));
}

/// Clean room answer 336: a row with right text never gets the wrap flag.
#[test]
fn a_row_with_right_text_does_not_wrap() {
    let wrapped = format!("tip:AddDoubleLine('{LEFT}', '{RIGHT}', 1, 1, 1, 1, 1, 1, true)");
    let plain = format!("tip:AddDoubleLine('{LEFT}', '{RIGHT}', 1, 1, 1, 1, 1, 1)");
    let (source, target) = widths(&wrapped, &plain);
    assert!((source - target).abs() < 0.01, "{source} {target}");
}

/// The content width that the glyphs of the filled `RowSource` give.
#[cfg(not(feature = "client-wrath"))]
fn content_width(fill: &str) -> f64 {
    let measured = |fill: &str| {
        let env = env_with(&format!(
            "local tip = RowSource tip:AddLine('t') {fill} tip:Show()"
        ));
        let mut state = env.state().borrow_mut();
        let id = state.widgets.get_id_by_name("RowSource").unwrap();
        let mut fonts = wow_ui_sim::render::font::WowFontSystem::new();
        let (width, _) = wow_ui_sim::tooltip_measure::measure_tooltip(&mut state, id, &mut fonts);
        f64::from(width)
    };
    measured(fill) - measured("tip:SetMinimumWidth(900)") + 900.0
}

#[cfg(not(feature = "client-wrath"))]
const WRAP_LIMIT: f64 = 230.4;

/// A row of `count` equal words.
#[cfg(not(feature = "client-wrath"))]
fn words(count: usize, wrap: bool) -> String {
    let text = vec!["wwwww"; count].join(" ");
    format!("tip:AddLine('{text}', 1, 1, 1, {wrap})")
}

/// The width of the most words that go on one line at the wrap limit, with the space at the break.
/// The last letter keeps its step to the space. The space does not count for the break (clean room
/// answer 291), but it does for the width (answer 471, VERIFIED on Retail, Forever and Mists).
#[cfg(not(feature = "client-wrath"))]
fn longest_line() -> f64 {
    let of = |text: &str| content_width(&format!("tip:AddLine('{text}')"));
    let space = of(" w") - of("w");
    let step_less_end = of("w w") - of(" w") - of("w");
    let lines = (1..=10).map(|count| content_width(&words(count, false)) + step_less_end);
    let longest = lines.take_while(|width| *width <= WRAP_LIMIT).last();
    longest.expect("one word is shorter than the wrap limit") + space
}

/// Clean room answer 337, Q3: the longest line of a wrapped text sets the width on Retail, PTR and
/// Forever (VERIFIED). Mists keeps the wrap limit (VERIFIED), and Era and Anniversary follow it
/// (INFERRED). A right text on any row keeps the limit on each client.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_text_that_breaks_is_as_wide_as_its_longest_line() {
    let text = words(10, true);
    let longest = longest_line();
    for fill in [text.clone(), format!("tip:AddLine('short') {text}")] {
        let width = content_width(&fill);
        if wow_ui_sim::client_profile::ACTIVE.is_classic() {
            assert!((width - WRAP_LIMIT).abs() < 0.05, "{fill}: {width}");
        } else {
            assert!(
                (width - longest).abs() < 0.05,
                "{fill}: {width}, not {longest}"
            );
        }
    }
    let with_right = content_width(&format!("{text} tip:AddDoubleLine('a', 'b')"));
    assert!((with_right - WRAP_LIMIT).abs() < 0.05, "{with_right}");
}

/// Clean room answer 337, Q4: the limit stays 230.4 with the force argument, and the minimum width
/// is only a floor.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_forced_minimum_width_does_not_change_the_wrap_limit() {
    let text = words(10, false);
    let forced = content_width(&format!("tip:SetMinimumWidth(100, true) {text}"));
    assert!((forced - WRAP_LIMIT).abs() < 0.05, "{forced}");
    let short = content_width("tip:SetMinimumWidth(100, true) tip:AddLine('short')");
    assert!((short - 100.0).abs() < 0.05, "{short}");
}

/// Clean room answer 337, Q4: VERIFIED on Retail, PTR, Forever and Mists, INFERRED on Era and
/// Anniversary.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn clear_lines_keeps_only_a_forced_minimum_width() {
    env_with(
        r#"
        local function width() return (RowSource:GetMinimumWidth()) end
        RowSource:SetMinimumWidth(300)
        RowSource:ClearLines()
        assert(width() == 0, width())
        RowSource:SetMinimumWidth(300, true)
        RowSource:ClearLines()
        assert(width() == 300, width())
        "#,
    );
    let text = words(10, false);
    let kept = content_width(&format!(
        "tip:SetMinimumWidth(100, true) tip:ClearLines() {text}"
    ));
    assert!((kept - WRAP_LIMIT).abs() < 0.05, "{kept}");
}

/// Clean room answer 337, Q3. The other clients have no `SetShrinkToFitWrapped`.
#[cfg(not(any(feature = "client-wrath", classic_client_api)))]
#[test]
fn clear_lines_turns_the_fit_of_wrapped_rows_on() {
    let text = words(10, true);
    let off = content_width(&format!("tip:SetShrinkToFitWrapped(false) {text}"));
    assert!((off - WRAP_LIMIT).abs() < 0.05, "{off}");
    let cleared = format!("tip:SetShrinkToFitWrapped(false) tip:ClearLines() {text}");
    let on = content_width(&cleared);
    assert!(on < WRAP_LIMIT - 1.0, "{on}");
}

/// Lua helpers for a sized `RowSource`. `ROW_X(n)` is the distance of a left text from the left
/// side of the tooltip.
#[cfg(not(feature = "client-wrath"))]
const GEOMETRY: &str = r#"
    function NEAR(actual, expected, label)
        assert(math.abs(actual - expected) < 0.05, label .. ": " .. actual .. " is not " .. expected)
    end
    function ROW_POINT(row, wanted)
        for index = 1, row:GetNumPoints() do
            local point, relative, relativePoint, x, y = row:GetPoint(index)
            if point == wanted then return relative, relativePoint, x, y end
        end
        error("no point " .. wanted)
    end
    function ROW_X(index)
        local relative, relativePoint, x = ROW_POINT(_G["RowSourceTextLeft" .. index], "LEFT")
        assert(relative == RowSource and relativePoint == "LEFT")
        return x
    end
"#;

#[cfg(not(feature = "client-wrath"))]
fn geometry_env(script: &str) -> WowLuaEnv {
    let env = env_with(GEOMETRY);
    let fonts = wow_ui_sim::render::font::WowFontSystem::new();
    env.set_font_system(std::rc::Rc::new(std::cell::RefCell::new(fonts)));
    env.exec(script).unwrap();
    env
}

/// Clean room answer 337: the outer size is the content and 20.48, and a wrapped FontString gets
/// the content width (VERIFIED on Retail, PTR, Forever and Mists, INFERRED on Era and
/// Anniversary). The place of the first row is from Retail and INFERRED on the other clients.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn show_places_the_row_font_strings_and_gives_a_wrapped_row_its_width() {
    geometry_env(&format!(
        r#"
        RowSource:AddLine("title")
        RowSource:AddLine("{LEFT} {LEFT} {LEFT}", 1, 1, 1, true)
        RowSource:AddDoubleLine("left", "right")
        RowSource:Show()
        local content = RowSource:GetWidth() - 20.48
        NEAR(RowSourceTextLeft2:GetWidth(), content, "wrap width")
        local rows = {{ RowSourceTextLeft1, RowSourceTextLeft2, RowSourceTextLeft3 }}
        local height = 20.48 + 2 * 2
        for index, row in ipairs(rows) do
            NEAR(ROW_X(index), 10, "left side of row " .. index)
            local above, side, _, y = ROW_POINT(row, "TOP")
            assert(above == (rows[index - 1] or RowSource), "row above " .. index)
            assert(side == (index == 1 and "TOP" or "BOTTOM"), side)
            NEAR(y, index == 1 and -10 or -2, "top of row " .. index)
            height = height + row:GetHeight()
        end
        assert(rows[2]:GetHeight() > 1.5 * rows[3]:GetHeight(), "row 2 has more than one line")
        NEAR(RowSource:GetHeight(), height, "height")
        local relative, side, x = ROW_POINT(RowSourceTextRight3, "RIGHT")
        assert(relative == rows[3] and side == "LEFT", side)
        NEAR(x, content, "right side of the right text")
        "#
    ));
}

/// A row that no longer wraps does not keep the width of the wrapped row before it. No
/// `ClearLines` comes between them.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_new_row_does_not_keep_the_width_of_an_old_wrapped_row() {
    geometry_env(&format!(
        r#"
        RowSource:AddLine("{LEFT} {LEFT} {LEFT}", 1, 1, 1, true)
        RowSource:Show()
        local wrapped = RowSourceTextLeft1:GetWidth()
        RowSource:SetText("short")
        RowSource:Show()
        assert(RowSourceTextLeft1:GetWidth() < wrapped / 2, RowSourceTextLeft1:GetWidth())
        "#
    ));
}

/// Clean room answers 336 and 337: the offset moves the left text and adds width. In a wrapped row
/// it takes its room from the text; only Retail, PTR and Forever then also add it to the width.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_offset_of_add_line_moves_the_left_text() {
    let env = geometry_env(
        r#"
        local function width(wrap, offset)
            RowSource:ClearLines()
            RowSource:AddLine("a text wider than the offset", 1, 1, 1, wrap, offset)
            RowSource:Show()
            return RowSource:GetWidth()
        end
        WRAPPED = width(true, 10) - width(true)
        width(true, 10)
        NEAR(RowSourceTextLeft1:GetWidth(), RowSource:GetWidth() - 20.48 - 10, "wrap width")
        NEAR(ROW_X(1), 20, "wrapped text")
        local plain = width(false)
        NEAR(width(false, 10), plain + 10, "tooltip width")
        NEAR(ROW_X(1), 20, "text")
        "#,
    );
    let wrapped: f64 = env.eval("return WRAPPED").unwrap();
    let expected = if wow_ui_sim::client_profile::ACTIVE.is_classic() {
        0.0
    } else {
        10.0
    };
    assert!((wrapped - expected).abs() < 0.05, "{wrapped}");
    #[cfg(feature = "gui")]
    assert_eq!(painted_left_offset(&env), Some([20.0, 10.0]));
}

/// The place where the painter draws the first left text of `RowSource`.
#[cfg(all(feature = "gui", not(feature = "client-wrath")))]
fn painted_left_offset(env: &WowLuaEnv) -> Option<[f32; 2]> {
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("RowSource").unwrap();
    sim_gui::iced_app::tooltip::collect_tooltip_data(&state)[&id].left_text_offsets[0]
}

/// Clean room answer 337: the outer width has the `SetPadding` sides. The four sides and their
/// order are from Retail and INFERRED on the other clients.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn set_padding_adds_its_four_sides() {
    geometry_env(
        r#"
        RowSource:AddLine("x")
        RowSource:Show()
        local width, height = RowSource:GetSize()
        RowSource:SetPadding(3, 5, 7, 11)
        NEAR(RowSource:GetWidth(), width + 10, "width")
        NEAR(RowSource:GetHeight(), height + 16, "height")
        NEAR(ROW_X(1), 17, "left side")
        local _, _, _, y = ROW_POINT(RowSourceTextLeft1, "TOP")
        NEAR(y, -21, "top side")
        RowSource:SetPadding(2, 4)
        local right, bottom, left, top = RowSource:GetPadding()
        assert(right == 2 and bottom == 4 and left == 7 and top == 11, "omitted sides stay")
        "#,
    );
}

/// A row with right text does not wrap (clean room answer 336), and `|n` in its left text stays a
/// break (answer 378, c). `AddDoubleLine` and the line table of a native setter have their own code.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_row_with_right_text_keeps_its_line_break_and_does_not_wrap() {
    let assert_rows = r#"
        local left, right = RowSourceTextLeft2, RowSourceTextRight2
        assert(left:GetNumLines() == 2, "only its own break: " .. left:GetNumLines())
        assert(right:GetText() == "right")
        assert(RowSource:GetWidth() > left:GetStringWidth() + right:GetStringWidth(), "full width")
    "#;
    let text = r#"local text = string.rep("many words ", 40) .. "|nsecond line""#;
    geometry_env(&format!(
        r#"
        {text}
        RowTarget:AddLine("title")
        RowTarget:AddLine(text, 1, 1, 1, true)
        RowTarget:Show()
        assert(RowTargetTextLeft2:GetNumLines() > 2, "without right text the row wraps")

        RowSource:AddLine("title")
        RowSource:AddDoubleLine(text, "right", 1, 1, 1, 1, 1, 1, true)
        RowSource:Show()
        {assert_rows}
        "#
    ));
    if cfg!(any(
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    )) {
        geometry_env(&format!(
            r#"
            {text}
            C_TooltipInfo.GetSpellByID = function()
                return {{ lines = {{
                    {{ type = 0, leftText = "title" }},
                    {{ type = 0, leftText = text, rightText = "right", wrapText = true }},
                }} }}
            end
            RowSource:SetSpellByID(133)
            {assert_rows}
            "#
        ));
    }
}

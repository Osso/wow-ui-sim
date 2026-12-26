//! The row FontString is the one source of the text and color of a tooltip row
//! (docs/specs/tooltip-named-rows.md).

use wow_ui_sim::lua_api::WowLuaEnv;

fn env_with(script: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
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

/// Clean room answer 336: the offset belongs to the left text. Only Retail and PTR read it.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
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

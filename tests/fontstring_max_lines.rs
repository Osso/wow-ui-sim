//! A FontString's line limit: XML template, own attribute, `SetMaxLines`, the
//! number of lines drawn, and `IsTruncated()`.
#![cfg(feature = "gui")]

use sim_gui::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::font::{LineRule, TextFace, WowFontSystem};
use wow_ui_sim::render::glyph::GlyphAtlas;
use wow_ui_sim::render::inline_markup::WindowShape;
use wow_ui_sim::render::shader::GLYPH_ATLAS_TEX_INDEX;
use wow_ui_sim::render::single_line::{Line, drawn_line};
use wow_ui_sim::widget::TextOutline;

const XML: &str = r#"
    <Ui xmlns="http://www.blizzard.com/wow/ui/">
        <FontString name="OneLineTemplate" maxLines="1" virtual="true"/>
        <Frame name="TemplateOwner" parent="UIParent">
            <Size x="200" y="200"/>
            <Anchors><Anchor point="TOPLEFT"/></Anchors>
            <Layers><Layer level="ARTWORK">
                <FontString name="TemplateLimit" inherits="OneLineTemplate">
                    <Size x="200" y="200"/>
                    <Anchors><Anchor point="TOPLEFT"/></Anchors>
                </FontString>
            </Layer></Layers>
        </Frame>
        <Frame name="AttributeOwner" parent="UIParent">
            <Size x="200" y="200"/>
            <Anchors><Anchor point="TOPRIGHT"/></Anchors>
            <Layers><Layer level="ARTWORK">
                <FontString name="AttributeLimit" inherits="OneLineTemplate" maxLines="3">
                    <Size x="200" y="200"/>
                    <Anchors><Anchor point="TOPLEFT"/></Anchors>
                </FontString>
            </Layer></Layers>
        </Frame>
    </Ui>
"#;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(1024.0, 768.0);
    let dir = tempfile::tempdir().unwrap();
    let toc = dir.path().join("MaxLines.toc");
    std::fs::write(&toc, "## Title: MaxLines\nMaxLines.xml\n").unwrap();
    std::fs::write(dir.path().join("MaxLines.xml"), XML).unwrap();
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    env.exec(
        r#"
        for _, text in ipairs({ TemplateLimit, AttributeLimit }) do
            text:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
            text:SetText("A\nA\nA\nA\nA")
        end
        "#,
    )
    .unwrap();
    env
}

/// The corners of the glyph quads that show of the frame `owner`, in tenths of
/// a pixel.
fn glyphs(env: &WowLuaEnv, owner: &str) -> Vec<[i64; 2]> {
    glyphs_with(WowFontSystem::new_without_casc(), env, owner)
}

fn glyphs_with(mut fonts: WowFontSystem, env: &WowLuaEnv, owner: &str) -> Vec<[i64; 2]> {
    let mut atlas = GlyphAtlas::new();
    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
    let buckets = state.get_strata_buckets().expect("render buckets").clone();
    let batch = build_quad_batch_for_registry(
        RegistryQuadBatchParams::new(&state.widgets, (1024.0, 768.0), &buckets)
            .root_name(Some(owner))
            .text_ctx(Some((&mut fonts, &mut atlas))),
    );
    batch
        .vertices
        .iter()
        .filter(|vertex| vertex.tex_index == GLYPH_ATLAS_TEX_INDEX && vertex.color[3] > 0.0)
        .map(|vertex| vertex.position.map(|at| (at * 10.0).round() as i64))
        .collect()
}

/// Every drawn line holds one `A`, which is higher than a dot, so the tops of
/// the highest quads count the lines.
fn drawn_lines(env: &WowLuaEnv, owner: &str) -> usize {
    let quads: Vec<(i64, i64)> = glyphs(env, owner)
        .chunks(4)
        .map(|quad| {
            let top = quad.iter().map(|at| at[1]).min().unwrap_or_default();
            let bottom = quad.iter().map(|at| at[1]).max().unwrap_or_default();
            (top, bottom - top)
        })
        .collect();
    let highest = quads.iter().map(|&(_, height)| height).max();
    let tops = quads.iter().filter(|&&(_, height)| Some(height) == highest);
    tops.map(|&(top, _)| top).collect::<BTreeSet<_>>().len()
}

fn max_lines(env: &WowLuaEnv, name: &str) -> i64 {
    env.eval(&format!("return {name}:GetMaxLines()")).unwrap()
}

#[test]
fn template_attribute_and_setter_limit_the_drawn_lines() {
    let env = env();

    assert_eq!(max_lines(&env, "TemplateLimit"), 1);
    assert_eq!(drawn_lines(&env, "TemplateOwner"), 1);
    assert_eq!(max_lines(&env, "AttributeLimit"), 3);
    assert_eq!(drawn_lines(&env, "AttributeOwner"), 3);

    env.exec("TemplateLimit:SetMaxLines(2)").unwrap();
    assert_eq!(max_lines(&env, "TemplateLimit"), 2);
    assert_eq!(drawn_lines(&env, "TemplateOwner"), 2);

    env.exec("AttributeLimit:SetMaxLines(0)").unwrap();
    assert_eq!(max_lines(&env, "AttributeLimit"), 0);
    assert_eq!(drawn_lines(&env, "AttributeOwner"), 5);
}

fn use_fonts(env: &WowLuaEnv) {
    env.set_font_system(Rc::new(RefCell::new(WowFontSystem::new_without_casc())));
}

/// `ascii.ttf` as the test font: the widths and descenders of the first system
/// font are different on each machine.
fn fixed_fonts() -> WowFontSystem {
    let mut fonts = WowFontSystem::new_without_casc();
    let data = include_bytes!("fixtures/overhang_font/ascii.ttf").to_vec();
    assert!(fonts.register_font(FONT.unwrap(), data));
    fonts
}

#[test]
fn only_text_that_the_line_limit_cuts_is_truncated() {
    let env = WowLuaEnv::new().unwrap();
    use_fonts(&env);
    env.exec(
        r#"
        local fs = UIParent:CreateFontString(nil, "ARTWORK")
        fs:SetFont("Fonts\\FRIZQT__.TTF", 14, "")
        fs:SetPoint("CENTER")
        fs:SetWidth(200)
        fs:SetMaxLines(1)
        fs:SetText("Quests")
        assert(not fs:IsTruncated(), "a short text is truncated")
        fs:SetText(string.rep("Quests ", 40))
        assert(fs:IsTruncated(), "a long text is not truncated")
        fs:SetMaxLines(2)
        fs:SetText("Quests\nQuests")
        assert(not fs:IsTruncated(), "two lines within a limit of two are truncated")
        "#,
    )
    .unwrap();
}

/// A FontString at the center of the screen: `setup` sets its size and wrap,
/// then `IsTruncated()` reads `text`.
const TRUNCATION_CASE: &str = r#"
    local function case(expected, name, text, setup)
        local fs = UIParent:CreateFontString(nil, "ARTWORK")
        fs:SetFont("Fonts\\FRIZQT__.TTF", 14, "")
        fs:SetPoint("CENTER")
        setup(fs)
        fs:SetText(text)
        assert(fs:IsTruncated() == expected, name)
    end
    local long = string.rep("Quests ", 12)
    local word = string.rep("Quests", 12)
    local function wide(fs) fs:SetWidth(200) end
    local function box(height, limit)
        return function(fs) fs:SetSize(200, height); fs:SetMaxLines(limit or 0) end
    end
"#;

/// The case table of clean-room answer 203 (a).
#[test]
fn text_is_truncated_when_the_permitted_lines_do_not_hold_it() {
    let env = WowLuaEnv::new().unwrap();
    use_fonts(&env);
    env.exec(&format!(
        r#"{TRUNCATION_CASE}
        case(false, "wrapped text without a height or a limit", long, wide)
        case(false, "a height for all lines", long, box(200))
        case(true, "a height for fewer lines", long, box(20))
        case(false, "one line in a height below one line", "Quests", box(4))
        case(false, "a limit of one line that fits", "Quests", box(4, 1))
        case(true, "a second line by width", long, box(200, 1))
        case(true, "a second line by newline", "Quests\nQuests", box(200, 1))
        case(false, "a newline at the end", "Quests\n", box(200, 1))
        case(true, "two newlines at the end", "Quests\n\n", box(200, 1))
        case(false, "a limit that ignores the height", long, box(4, 20))
        case(true, "unwrapped text wider than the width", long, function(fs)
            fs:SetWidth(200); fs:SetWordWrap(false)
        end)
        case(false, "unwrapped text within the width", "Quests", function(fs)
            fs:SetWidth(200); fs:SetWordWrap(false)
        end)
        case(true, "a word wider than the width", word, wide)
        case(false, "non-space wrap continues the word", word, function(fs)
            fs:SetWidth(200); fs:SetNonSpaceWrap(true)
        end)
        case(true, "non-space wrap without room for the lines", word, function(fs)
            fs:SetSize(200, 20); fs:SetNonSpaceWrap(true)
        end)
        case(true, "a width from two anchors", word, function(fs)
            fs:ClearAllPoints()
            fs:SetPoint("LEFT", UIParent, "CENTER", -100, 0)
            fs:SetPoint("RIGHT", UIParent, "CENTER", 100, 0)
        end)
        case(true, "an inline icon and a word wider than the width",
            "|TInterface\\Icons\\Temp:12|t" .. word, wide)
        case(false, "wrapped text with an inline icon",
            "|TInterface\\Icons\\Temp:12|t " .. long, wide)
        "#
    ))
    .unwrap();
}

// Answer 203 (b): the answer changes with no other call in between.
#[test]
fn truncation_follows_the_text_width_and_limit_at_once() {
    let env = WowLuaEnv::new().unwrap();
    use_fonts(&env);
    env.exec(
        r#"
        local fs = UIParent:CreateFontString(nil, "ARTWORK")
        fs:SetFont("Fonts\\FRIZQT__.TTF", 14, "")
        fs:SetPoint("CENTER")
        fs:SetWidth(200)
        fs:SetMaxLines(1)
        fs:SetText("Quests")
        assert(not fs:IsTruncated(), "short")
        fs:SetText(string.rep("Quests ", 12))
        assert(fs:IsTruncated(), "after SetText")
        fs:SetWidth(2000)
        assert(not fs:IsTruncated(), "after SetWidth")
        fs:SetWidth(200)
        fs:SetMaxLines(20)
        assert(not fs:IsTruncated(), "after a higher limit")
        fs:SetMaxLines(2)
        assert(fs:IsTruncated(), "after a lower limit")
        fs:SetMaxLines(0)
        assert(not fs:IsTruncated(), "after no limit")
        "#,
    )
    .unwrap();
}

#[test]
fn automatic_height_counts_only_the_permitted_lines() {
    let env = WowLuaEnv::new().unwrap();
    use_fonts(&env);
    env.exec(
        r#"
        local fs = UIParent:CreateFontString(nil, "ARTWORK")
        fs:SetFont("Fonts\\FRIZQT__.TTF", 14, "")
        fs:SetPoint("CENTER")
        fs:SetWidth(200)
        fs:SetMaxLines(1)
        fs:SetText("A\nA\nA")
        local one = fs:GetLineHeight()
        assert(math.abs(fs:GetHeight() - one) < 0.5, "height " .. fs:GetHeight())
        assert(math.abs(fs:GetStringHeight() - one) < 0.5, "string height")
        fs:SetMaxLines(3)
        assert(math.abs(fs:GetHeight() - one) < 0.5, "SetMaxLines changed the size")
        fs:SetText("B\nB\nB")
        assert(fs:GetHeight() > 2 * one, "the next measurement kept one line")
        fs:SetMaxLines(1)
        fs:SetText("|TInterface\\Icons\\Temp:12|t A\nA\nA")
        assert(fs:GetHeight() < 2 * one, "icon text height " .. fs:GetHeight())
        "#,
    )
    .unwrap();
}

// Answer 203 (c). A stored height ignores a later line limit or wrap flag until
// a clear, here an equal `SetWidth` (answer 286 a).
#[test]
fn line_count_and_string_height_count_their_own_lines() {
    let env = WowLuaEnv::new().unwrap();
    use_fonts(&env);
    env.exec(
        r#"
        local fs = UIParent:CreateFontString(nil, "ARTWORK")
        fs:SetFont("Fonts\\FRIZQT__.TTF", 14, "")
        fs:SetPoint("CENTER")
        fs:SetSize(200, 200)
        fs:SetText(string.rep("Quests ", 12))
        local line, all = fs:GetLineHeight(), fs:GetNumLines()
        assert(all > 2, "lines " .. all)
        local function height(lines, case)
            local actual = fs:GetStringHeight()
            assert(math.abs(actual - lines * line) < 0.5, case .. ": " .. actual)
            assert(fs:GetNumLines() == all, case .. ": lines " .. fs:GetNumLines())
        end
        height(all, "a height for all lines")
        fs:SetMaxLines(1)
        height(all, "a stored height under a later line limit")
        fs:SetWidth(200)
        height(1, "a line limit")
        fs:SetMaxLines(0)
        fs:SetHeight(2 * line + 1)
        height(2, "an explicit height")

        fs:SetMaxLines(1)
        fs:SetWordWrap(false)
        height(2, "a stored height after the word wrap flag")
        fs:SetWidth(200)
        local actual = fs:GetStringHeight()
        assert(math.abs(actual - line) < 0.5, "word wrap off: " .. actual)
        assert(fs:GetNumLines() > 1, "word wrap off stopped the line counter")

        local anchored = UIParent:CreateFontString(nil, "ARTWORK")
        anchored:SetFont("Fonts\\FRIZQT__.TTF", 14, "")
        anchored:SetPoint("LEFT", UIParent, "CENTER", -100, 0)
        anchored:SetPoint("RIGHT", UIParent, "CENTER", 100, 0)
        anchored:SetMaxLines(1)
        anchored:SetText(string.rep("Quests ", 12))
        local count = anchored:GetNumLines()
        local full = anchored:GetStringHeight()
        assert(count > 2 and math.abs(full - count * line) < 0.5, "anchored: " .. full)

        local low = UIParent:CreateFontString(nil, "ARTWORK")
        low:SetFont("Fonts\\FRIZQT__.TTF", 14, "")
        low:SetPoint("TOP", UIParent, "CENTER", 0, line / 2)
        low:SetPoint("BOTTOM", UIParent, "CENTER", 0, -line / 2)
        low:SetWidth(200)
        low:SetText(string.rep("Quests ", 12))
        full = low:GetStringHeight()
        assert(low:GetNumLines() == count, "low: lines " .. low:GetNumLines())
        assert(math.abs(full - count * line) < 0.5, "low: " .. full)

        anchored:SetText(string.rep("a\n", 1100))
        assert(anchored:GetNumLines() == 1024, anchored:GetNumLines())
        "#,
    )
    .unwrap();
}

/// The header scales its text down while `IsTruncated()` is true.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn original_objective_tracker_header_keeps_its_scale_with_a_short_title() {
    let (env, _) = crate::common::blizzard_addon_harness::build_blizzard_addon_closure_env(
        &crate::common::blizzard_ui_dir(),
        &["Blizzard_ObjectiveTracker"],
        &[],
    );
    use_fonts(&env);
    env.exec(
        r#"
        local text = QuestObjectiveTracker.Header.Text
        assert(text:GetMaxLines() == 1 and text:GetWidth() == 200, "not the original header")
        QuestObjectiveTracker:SetHeader("Quests")
        assert(not text:IsTruncated(), "a short title is truncated")
        assert(text:GetTextScale() == 1, text:GetTextScale())
        "#,
    )
    .unwrap();
}

// The limit belongs to the FontString: no font object holds or replaces it.
#[test]
fn a_font_object_keeps_the_line_limit_of_the_font_string() {
    env()
        .exec(
            r#"
        local font = CreateFont("LimitlessFont")
        assert(font.SetMaxLines == nil and font.GetMaxLines == nil, "a Font has a line limit")
        font:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
        for _, limit in ipairs({ 3, 1 }) do
            local text = UIParent:CreateFontString(nil, "ARTWORK")
            text:SetMaxLines(limit)
            text:SetFontObject(font)
            assert(text:GetMaxLines() == limit, "SetFontObject replaced the limit")
            font:SetTextColor(1, 0, 0)
            assert(text:GetMaxLines() == limit, "a font update replaced the limit")
        end
        "#,
        )
        .unwrap();
}

/// `region(name, text, setup)` makes the frame `name` with one FontString that
/// has word wrap off. `one` and `two` are heights of one and two lines.
const REGION: &str = r#"
    function region(name, text, setup)
        local owner = CreateFrame("Frame", name, UIParent)
        owner:SetAllPoints()
        local fs = owner:CreateFontString(nil, "ARTWORK")
        fs:SetFont("Fonts\\FRIZQT__.TTF", 14, "")
        fs:SetPoint("TOP", 0, -20)
        fs:SetWordWrap(false)
        setup(fs)
        fs:SetText(text)
        return fs
    end
    function one(fs) fs:SetSize(200, 20) end
    function two(fs) fs:SetSize(200, 40) end
    function auto(fs) end
"#;

fn one_line_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(1024.0, 768.0);
    use_fonts(&env);
    env.exec(REGION).unwrap();
    env
}

/// `text` draws the same glyph quads as the literal `drawn`, both set up by
/// the Lua function `setup`.
fn assert_draws(env: &WowLuaEnv, case: &str, (text, drawn): (&str, &str), setup: &str) {
    env.exec(&format!(
        "region('Case{case}', '{text}', {setup}); region('Control{case}', '{drawn}', {setup})"
    ))
    .unwrap();
    assert_as_control(env, case);
}

// Answer 205 (1).
#[test]
fn word_wrap_off_draws_one_line_and_marks_a_lost_line() {
    let env = one_line_env();
    let text = r"first\nsecond";
    assert_draws(&env, "OneLineHeight", (text, "first..."), "one");
    assert_draws(&env, "TwoLineHeight", (text, "first"), "two");
    assert_draws(&env, "AutomaticHeight", (text, "first..."), "auto");
    assert_draws(&env, "BarEscape", ("first|nsecond", "first||..."), "auto");
    assert_draws(&env, "NewlineAtTheEnd", (r"first\n", "first"), "one");
}

// Answer 277 (c): non-space wrap does not change the stop after the first line.
#[test]
fn non_space_wrap_draws_no_second_line_with_word_wrap_off() {
    let env = one_line_env();
    env.exec(
        r#"
        function split(size)
            return function(fs) size(fs); fs:SetNonSpaceWrap(true) end
        end
        "#,
    )
    .unwrap();
    let text = r"first\nsecond";
    assert_draws(&env, "SplitTwo", (text, "first"), "split(two)");
    assert_draws(&env, "SplitOne", (text, "first..."), "split(one)");
    assert_draws(&env, "SplitAutomatic", (text, "first..."), "split(auto)");
    env.exec(
        r#"
        local fs = region("SplitWord", string.rep("Quest", 20), split(two))
        assert(fs:GetNumLines() > 1, "lines " .. fs:GetNumLines())
        "#,
    )
    .unwrap();
    assert_eq!(drawn_lines(&env, "SplitWord"), 1);
}

// Answer 205 (1) to (3).
#[test]
fn word_wrap_off_measures_one_line_and_counts_two() {
    one_line_env()
        .exec(
            r#"
        local fs = region("Getters", "first\nsecond", auto)
        local line = fs:GetLineHeight()
        local function near(actual, lines) return math.abs(actual - lines * line) < 0.5 end
        assert(near(fs:GetHeight(), 1), "automatic height " .. fs:GetHeight())
        assert(near(fs:GetStringHeight(), 1), "string height " .. fs:GetStringHeight())
        assert(fs:GetNumLines() == 2, "lines " .. fs:GetNumLines())
        assert(fs:IsTruncated(), "automatic height")
        assert(fs:GetText() == "first\nsecond", "stored text")
        two(fs)
        assert(not fs:IsTruncated(), "two line height")
        one(fs)
        assert(fs:IsTruncated(), "one line height")
        fs:SetText("first\n")
        assert(not fs:IsTruncated(), "a newline at the end")

        local unwrapped = region("Unwrapped", "first\nsecond", function(fs)
            fs:SetNonSpaceWrap(true)
        end)
        assert(near(unwrapped:GetHeight(), 1), "non-space wrap " .. unwrapped:GetHeight())
        "#,
        )
        .unwrap();
}

/// Two texts of `words` words in their own width less `less` screen pixels:
/// `Case{case}`, and `Control{case}`, which keeps its automatic width. Returns
/// the line count that Lua reads from the first.
fn wrap_in_own_width(env: &WowLuaEnv, case: &str, args: (usize, f64, bool, f64)) -> i64 {
    let (words, ui_scale, non_space, less) = args;
    env.eval(&format!(
        r#"
        local text = string.rep("A ", {words} - 1) .. "A"
        local function setup(fs)
            fs:GetParent():SetScale({ui_scale})
            fs:SetWordWrap(true)
            fs:SetNonSpaceWrap({non_space})
        end
        region("Control{case}", text, setup)
        local fs = region("Case{case}", text, setup)
        fs:SetWidth(fs:GetStringWidth() - {less} / {ui_scale})
        return fs:GetNumLines()
        "#
    ))
    .unwrap()
}

// A width goes through the UI scale before the text is drawn in it.
#[test]
fn a_text_in_exactly_its_own_width_draws_its_last_word() {
    let env = one_line_env();
    let scales = [
        ("Full", 1.0),
        ("Small", 0.64),
        ("Rounded", 0.71),
        ("Large", 0.9),
    ];
    for (scale_name, ui_scale) in scales {
        for non_space in [false, true] {
            for words in 2..=12 {
                let case = format!("{scale_name}{non_space}{words}");
                let lines = wrap_in_own_width(&env, &case, (words, ui_scale, non_space, 0.0));
                assert_eq!(lines, 1, "{case}: GetNumLines()");
                assert_eq!(drawn_lines(&env, &format!("Case{case}")), 1, "{case}");
                let drawn = glyphs(&env, &format!("Case{case}")).len();
                let control = glyphs(&env, &format!("Control{case}")).len();
                assert!(control >= 4 * words, "{case}: {control} corners");
                assert_eq!(drawn, control, "{case}: glyph corners");
            }
        }
    }
}

// The width of a line is rounded up to whole screen pixels, and only a wider text
// wraps (answer 291 B1 and C). A text is a whole number of pixels wide.
#[test]
fn a_text_wider_than_its_width_still_wraps() {
    let env = one_line_env();
    for (scale_name, ui_scale) in [("Full", 1.0), ("Small", 0.64), ("Large", 0.9)] {
        for non_space in [false, true] {
            for (less_name, less, expected) in [("Part", 0.9, 1), ("Whole", 1.1, 2)] {
                let case = format!("{less_name}{scale_name}{non_space}");
                let lines = wrap_in_own_width(&env, &case, (6, ui_scale, non_space, less));
                assert_eq!(lines, expected, "{case}: GetNumLines()");
                let drawn = drawn_lines(&env, &format!("Case{case}"));
                assert_eq!(drawn, expected as usize, "{case}");
            }
        }
    }
}

/// `width_of(text, ui_scale, text_scale)` is `GetStringWidth()` of `text`. Letters
/// have whole screen pixels, so the width in units is different at each UI scale.
/// `pair` draws `text` in the width of `fits`, and in `Control{case}` the text
/// `fits` by the path that never cuts (both wraps on). Returns `IsTruncated()`.
const PAIR: &str = r#"
    long = "Questing in Northrend"
    local probe_owner = CreateFrame("Frame", nil, UIParent)
    local probe = probe_owner:CreateFontString(nil, "ARTWORK")
    probe:SetFont("Fonts\\FRIZQT__.TTF", 14, "")
    function width_of(text, ui_scale, text_scale)
        probe_owner:SetScale(ui_scale)
        probe:SetTextScale(text_scale)
        probe:SetText(text)
        return probe:GetStringWidth()
    end
    function pair(case, text, fits, ui_scale, text_scale, justify)
        local function setup(fs)
            fs:GetParent():SetScale(ui_scale)
            fs:SetTextScale(text_scale)
            fs:SetJustifyH(justify)
            fs:SetWidth(width_of(fits, ui_scale, text_scale))
        end
        local cut = region("Case" .. case, text, setup)
        region("Control" .. case, fits, function(fs)
            setup(fs); fs:SetWordWrap(true); fs:SetNonSpaceWrap(true)
        end)
        return cut:IsTruncated()
    end
"#;

/// The frames `Case{case}` and `Control{case}` draw the same glyph quads.
fn assert_as_control(env: &WowLuaEnv, case: &str) {
    let control = glyphs(env, &format!("Control{case}"));
    assert!(!control.is_empty(), "{case}: nothing drawn");
    assert_eq!(glyphs(env, &format!("Case{case}")), control, "{case}");
}

// Answer 205 (1) and (4): "..." is drawn exactly when the text is truncated.
#[test]
fn a_too_wide_line_ends_in_dots_exactly_when_it_is_truncated() {
    let env = one_line_env();
    env.exec(PAIR).unwrap();
    // UI scale, text scale and justification.
    for (scale, args) in [
        ("Plain", "1, 1, 'LEFT'"),
        ("UiScale", "0.64, 1, 'CENTER'"),
        ("TextScale", "1, 1.5, 'RIGHT'"),
    ] {
        for (part, fits, truncated) in [("Exact", "long", false), ("Cut", "'Quest...'", true)] {
            let case = format!("{scale}{part}");
            let call = format!("return pair('{case}', long, {fits}, {args})");
            assert_eq!(env.eval::<bool>(&call).unwrap(), truncated, "{case}");
            assert_as_control(&env, &case);
        }
    }
    env.exec(
        r#"
        local auto_width = region("CaseAutomatic", long, auto)
        region("ControlAutomatic", long, function(fs) fs:SetWordWrap(true) end)
        assert(not auto_width:IsTruncated(), "automatic width")
        "#,
    )
    .unwrap();
    assert_as_control(&env, "Automatic");
}

const FONT: Option<&str> = Some("Fonts\\FRIZQT__.TTF");
const FACE: TextFace<'static> = TextFace {
    path: FONT,
    size: 14.0,
    outline: TextOutline::None,
    shadow_room: 0,
    rule: LineRule::Pixel { px_per_unit: 1.0 },
    window: WindowShape::STANDARD,
};

fn text_width(text: &str) -> f32 {
    fixed_fonts().measure_text_width(text, &FACE)
}

/// What `text` draws in `width` with `lines` permitted lines, and the
/// characters it keeps before the dots.
fn drawn(
    text: &str,
    width: f32,
    (lines, word_wrap, non_space_wrap): (u32, bool, bool),
) -> (String, Option<usize>) {
    let line = Line {
        text,
        face: FACE,
        width: Some(width),
        lines,
        word_wrap,
        non_space_wrap,
        indent: 0.0,
    };
    let drawn = drawn_line(&mut fixed_fonts(), &line);
    (drawn.text, drawn.cut.map(|cut| cut.kept))
}

/// One line with word wrap off, in the width of the visible text of `fits`
/// plus `more`.
fn cut(text: &str, fits: &str, more: f32) -> (String, Option<usize>) {
    drawn(text, text_width(fits) + more, (1, false, false))
}

fn dots(text: &str, kept: usize) -> (String, Option<usize>) {
    (text.to_string(), Some(kept))
}

#[test]
fn the_cut_falls_between_whole_characters_color_codes_and_links() {
    assert_eq!(
        cut("|cffff0000Questing|r in Northrend", "Quest...", 0.0),
        dots("|cffff0000Quest...|r", 5)
    );
    assert_eq!(
        cut("|cffff0000|Hquest:1|h[Questing]|h|r", "[Que...", 0.0),
        dots("|cffff0000|Hquest:1|h[Que...|h|r", 4)
    );
    assert_eq!(cut("éééééééééé", "ééé...", 0.0), dots("ééé...", 3));
    // The icon is 14 * 14 / 11.2 = 17.5 units wide: two units do not hold the
    // "Q" after it.
    let icon = r"|TInterface\Icons\Temp:14|t";
    assert_eq!(
        cut(&format!("{icon}Questing in Northrend"), "...", 19.5),
        dots(&format!("{icon}..."), 0)
    );
    // A lost newline line removes characters until "..." fits.
    assert_eq!(cut("first\nsecond", "fir...", 0.0), dots("fir...", 3));
}

// Answer 420 (B 1): the cut takes `|n` apart, and its bar is a letter. A line
// feed leaves nothing.
#[test]
fn the_cut_leaves_the_bar_of_a_newline_escape() {
    assert_eq!(cut("first|nsecond", "first|...", 1.0), dots("first|...", 6));
    assert_eq!(cut("first|nsecond", "first...", 0.5), dots("first...", 5));
    assert_eq!(cut("first\nsecond", "first|...", 1.0), dots("first...", 5));
    let wrapped = drawn("first|nsecond", 500.0, (1, true, false));
    assert_eq!(wrapped, dots("first|...", 6));
}

// Answer 420 (B 1): with two permitted lines the dots go on line 2, which is not
// drawn with word wrap off. Line 1 fills the width, so "first..." does not fit.
#[test]
fn a_too_wide_second_line_leaves_the_first_line_whole() {
    let two_lines = |text, word_wrap| drawn(text, text_width("first") + 1.0, (2, word_wrap, false));
    for text in ["first|nsecond line", "first\nsecond line"] {
        assert_eq!(two_lines(text, false), ("first".to_string(), None));
    }
    let (wrapped, kept) = two_lines("first|nQuestingInNorthrend", true);
    assert!(
        wrapped.starts_with("first|n") && wrapped.ends_with("..."),
        "{wrapped}"
    );
    assert!(kept.is_some_and(|kept| kept >= 6), "{kept:?}");
    let (first, kept) = two_lines("first line|nsecond", false);
    assert!(first.ends_with("...") && kept.is_some(), "{first}");
}

// Answer 420 (B 4).
#[test]
fn the_cut_keeps_a_doubled_bar_as_one_letter() {
    assert_eq!(cut("a||bcdefgh", "a|...", 0.5), dots("a||...", 2));
}

// Answers 206 (5a) and 419 (4): the client takes an icon escape apart from its
// end, and its remaining characters are letters. The icon is 80 units wide.
#[test]
fn the_cut_goes_through_an_icon_escape() {
    let icon = r"|TInterface\Icons\Temp:64|t";
    assert_eq!(cut(icon, "...", 1.0), dots("...", 0));
    assert_eq!(cut(icon, "|...", 1.0), dots("|...", 1));
    assert_eq!(cut(icon, "|TInt...", 1.0), dots("|TInt...", 5));
    assert_eq!(
        cut(&format!("ok {icon} on"), "ok |T...", 1.0),
        dots("ok |T...", 5)
    );
    assert_eq!(cut("|A:icon:64:64|a", "|A:i...", 1.0), dots("|A:i...", 4));
    // The color and the link stay open up to the dots.
    assert_eq!(
        cut(&format!("|cffff0000|Hquest:1|h{icon}|h|r"), "|TIn...", 1.0),
        dots("|cffff0000|Hquest:1|h|TIn...|h|r", 4)
    );
    // Without its end the escape is text from the start.
    assert_eq!(cut("|TInterface", "|TInt...", 1.0), dots("|TInt...", 5));
}

// Answer 417 (points 2 and 4), for the arrow of a dropdown: in a 4:3 window an
// icon of 16 is 14.29 units wide at font 10 and 17.14 at font 12, also as the
// first item.
#[test]
fn an_icon_is_cut_only_when_its_scaled_width_leaves_the_box() {
    let is_cut = |size: f32| {
        let line = Line {
            text: r"|TInterface\Buttons\Arrow:16:16|t",
            face: TextFace { size, ..FACE },
            width: Some(15.0),
            lines: 1,
            word_wrap: false,
            non_space_wrap: false,
            indent: 0.0,
        };
        drawn_line(&mut fixed_fonts(), &line).cut.is_some()
    };
    assert!(!is_cut(10.0));
    assert!(is_cut(12.0));
}

// The same case by `IsTruncated()`, which lays out the text as drawing does
// (answers 203 (a) and 417, point 5), with a font system and without one.
#[test]
fn an_icon_alone_is_truncated_exactly_when_it_is_cut() {
    let plain = WowLuaEnv::new().unwrap();
    let shaped = WowLuaEnv::new().unwrap();
    use_fonts(&shaped);
    for env in [plain, shaped] {
        env.set_screen_size(1024.0, 768.0);
        env.exec(
            r#"
            local function is_truncated(font, wrap, text)
                local fs = UIParent:CreateFontString(nil, "ARTWORK")
                fs:SetFont("Fonts\\FRIZQT__.TTF", font, "")
                fs:SetPoint("CENTER")
                fs:SetSize(15, 10)
                fs:SetWordWrap(wrap)
                fs:SetText(text)
                return fs:IsTruncated()
            end
            local icon = "|TInterface\\Buttons\\Arrow:16:16|t"
            for _, wrap in ipairs({ false, true }) do
                assert(not is_truncated(10, wrap, icon), "14.29 units in 15")
                assert(is_truncated(12, wrap, icon), "17.14 units in 15")
                assert(not is_truncated(12, wrap, ""), "no text")
                assert(not is_truncated(12, wrap, "|cffff0000|r"), "only a color")
            end
            "#,
        )
        .unwrap();
    }
}

// Answer 419: the written text counts, so escapes alone are one line. An icon
// that the cut removes does not raise it. With a font system and without one.
#[test]
fn text_of_only_escapes_has_one_line() {
    let plain = WowLuaEnv::new().unwrap();
    let shaped = WowLuaEnv::new().unwrap();
    use_fonts(&shaped);
    for env in [plain, shaped] {
        env.set_screen_size(1024.0, 768.0);
        env.exec(
            r#"
            local function check(font, text, lines, height, truncated)
                local fs = UIParent:CreateFontString(nil, "ARTWORK")
                fs:SetFont("Fonts\\FRIZQT__.TTF", font, "")
                fs:SetPoint("CENTER")
                fs:SetWidth(15)
                fs:SetWordWrap(false)
                fs:SetText(text)
                local case = font .. " " .. text .. ": "
                assert(fs:GetNumLines() == lines, case .. fs:GetNumLines())
                local line = fs:GetLineHeight()
                local expected = height == "line" and line or height
                local actual = fs:GetStringHeight()
                assert(math.abs(actual - expected) < 0.5, case .. actual)
                assert(fs:IsTruncated() == truncated, case .. "truncated")
                return line
            end
            local icon = "|TInterface\\Buttons\\Arrow:16:16|t"
            check(12, "|cffff0000|r", 1, "line", false)
            check(12, "", 0, 0, false)
            local line = check(12, icon, 1, "line", true)
            assert(line < 17, "the icon is higher than a line: " .. line)
            check(10, icon, 1, 14.29, false)

            local auto = UIParent:CreateFontString(nil, "ARTWORK")
            auto:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
            auto:SetPoint("CENTER")
            auto:SetText("|cffff0000|r")
            assert(math.abs(auto:GetHeight() - auto:GetLineHeight()) < 0.5, auto:GetHeight())
            assert(auto:GetStringWidth() == 0, auto:GetStringWidth())
            "#,
        )
        .unwrap();
    }
}

// Answer 206 (5b): the dots take the color of their position in the source.
#[test]
fn the_dots_have_the_color_of_their_position() {
    assert_eq!(
        cut("|cffff0000Quest|ring in Northrend", "Quest...", 0.0),
        dots("|cffff0000Quest|r...", 5)
    );
    assert_eq!(
        cut("Quest |cffff0000Northrend|r", "Quest No...", 0.0),
        dots("Quest |cffff0000No...|r", 8)
    );
}

// Answer 206 (6).
#[test]
fn a_width_below_the_dots_draws_as_many_dots_as_fit() {
    let two = text_width("..") + 0.5;
    assert_eq!(drawn("Questing", two, (1, false, false)), dots("..", 0));
    assert_eq!(drawn("Questing", two, (0, true, false)), dots("..\n.", 0));
    assert_eq!(drawn("Questing", 1.0, (1, false, false)), dots("", 0));
}

// Answer 206 (3) and (4).
#[test]
fn a_word_wider_than_the_width_ends_the_text_without_non_space_wrap() {
    let width = text_width("Quest...");
    let text = "ok Questing on";
    assert_eq!(drawn(text, width, (0, true, false)), dots("ok Quest...", 8));
    assert_eq!(
        drawn(text, width, (0, true, true)),
        (text.to_string(), None)
    );
}

// Answer 206 (1) and (2): with word wrap on, the line limit or the height ends
// the text with "...".
#[test]
fn wrapped_text_beyond_the_permitted_lines_ends_in_dots() {
    let env = one_line_env();
    let text = r"first\nsecond\nthird";
    let kept = r"first\nsecond...";
    let limited = "function(fs) two(fs); fs:SetWordWrap(true); fs:SetMaxLines(2) end";
    assert_draws(&env, "LineLimit", (text, kept), limited);
    let high = "function(fs) two(fs); fs:SetWordWrap(true) end";
    assert_draws(&env, "Height", (text, kept), high);
}

// Answer 206 (7a): the Button gives its own text one anchor and no size.
#[test]
fn default_button_text_has_one_anchor_and_is_not_cut() {
    let env = one_line_env();
    env.exec(
        r#"
        local button = CreateFrame("Button", "Narrow", UIParent)
        button:SetSize(20, 20)
        button:SetPoint("CENTER")
        button:SetText("Questing")
        local fs = button:GetFontString()
        fs:SetFont("Fonts\\FRIZQT__.TTF", 14, "")
        assert(fs:GetNumPoints() == 1 and fs:GetPoint(1) == "CENTER", "anchor")
        assert(fs:GetWidth() > 20 and not fs:IsTruncated(), fs:GetWidth())

        local font = CreateFont("LeftButtonFont")
        font:SetFont("Fonts\\FRIZQT__.TTF", 14, "")
        font:SetJustifyH("LEFT")
        local left = CreateFrame("Button", nil, UIParent)
        left:SetNormalFontObject(font)
        left:SetText("Questing")
        local text = left:GetFontString()
        assert(text:GetNumPoints() == 1 and text:GetPoint(1) == "LEFT", "justified anchor")
        "#,
    )
    .unwrap();
    let drawn = glyphs(&env, "Narrow");
    assert_eq!(drawn.len(), "Questing".len() * 4, "one quad for each glyph");
    let left = drawn.iter().map(|at| at[0]).min().unwrap_or_default();
    let right = drawn.iter().map(|at| at[0]).max().unwrap_or_default();
    assert!(right - left > 200, "cut at the button: {left}..{right}");
}

/// The lowest edge of the glyphs that show of `owner`, and the lower edge of
/// `region`, both in tenths of a pixel from the top of the screen.
fn bottoms(env: &WowLuaEnv, owner: &str, region: &str) -> (i64, i64) {
    let glyph = glyphs_with(fixed_fonts(), env, owner)
        .iter()
        .map(|at| at[1])
        .max();
    let edge: f64 = env
        .eval(&format!("return 768 - {region}:GetBottom()"))
        .unwrap();
    (glyph.expect("glyphs"), (edge * 10.0).round() as i64)
}

/// The frame `Owner` with the FontString `Text` of five lines.
const FIVE_LINES: &str = r#"
    local owner = CreateFrame("Frame", "Owner", UIParent)
    owner:SetSize(200, 200); owner:SetPoint("CENTER")
    local fs = owner:CreateFontString("Text", "ARTWORK")
    fs:SetFont("Fonts\\FRIZQT__.TTF", 14, "")
    fs:SetPoint("TOPLEFT")
    fs:SetWidth(200)
    fs:SetText("A\nA\nA\nA\nA")
"#;

#[test]
fn text_beyond_the_permitted_lines_is_not_drawn() {
    let env = env();
    use_fonts(&env);
    env.exec(FIVE_LINES).unwrap();
    env.exec("Text:SetHeight(20)").unwrap();
    assert_eq!(drawn_lines(&env, "Owner"), 1);
    env.exec("Text:SetHeight(28)").unwrap();
    assert_eq!(drawn_lines(&env, "Owner"), 2);
    env.exec("Text:SetMaxLines(2); Text:SetHeight(22)").unwrap();
    assert_eq!(drawn_lines(&env, "Owner"), 2);
}

// Answer 277 (d): `maxLines` limits a height only at an explicit width. With
// the width of two anchors the string height, the height and the rectangle hold
// all five lines, and two are drawn.
#[test]
fn a_line_limit_leaves_the_height_at_an_anchored_width() {
    let env = env();
    use_fonts(&env);
    env.exec(
        r#"
        function limited(name, setup)
            local owner = CreateFrame("Frame", name, UIParent)
            owner:SetSize(200, 200); owner:SetPoint("CENTER")
            local fs = owner:CreateFontString(nil, "ARTWORK")
            fs:SetFont("Fonts\\FRIZQT__.TTF", 14, "")
            fs:SetSpacing(3)
            fs:SetMaxLines(2)
            setup(fs)
            fs:SetText("A\nA\nA\nA\nA")
            return fs
        end
        function check(fs, lines)
            local height = lines * fs:GetLineHeight() + (lines - 1) * 3
            local _, _, _, rect = fs:GetRect()
            local got = { string = fs:GetStringHeight(), stored = fs:GetHeight(), rect = rect }
            for name, value in pairs(got) do
                assert(math.abs(value - height) < 0.01, name .. " " .. value .. " vs " .. height)
            end
            assert(fs:IsTruncated())
        end
        local function span(fs) fs:SetPoint("LEFT"); fs:SetPoint("RIGHT") end
        check(limited("Anchored", span), 5)
        -- A size of 0 is no explicit size.
        check(limited("ZeroSize", function(fs) span(fs); fs:SetSize(0, 0) end), 5)
        check(limited("ZeroWidth", function(fs) fs:SetWidth(50); fs:SetWidth(0); span(fs) end), 5)
        check(limited("Explicit", function(fs) fs:SetPoint("LEFT"); fs:SetWidth(200) end), 2)
        "#,
    )
    .unwrap();
    assert_eq!(drawn_lines(&env, "Anchored"), 2);
    assert_eq!(drawn_lines(&env, "Explicit"), 2);
}

#[test]
fn a_descender_below_the_last_line_is_drawn() {
    let env = env();
    env.set_font_system(Rc::new(RefCell::new(fixed_fonts())));
    env.exec(FIVE_LINES).unwrap();
    env.exec(r#"Text:SetFont("Fonts\\FRIZQT__.TTF", 40, ""); Text:SetText("gjy")"#)
        .unwrap();
    let (glyph, edge) = bottoms(&env, "Owner", "Text");
    assert!(glyph > edge, "glyphs end at {glyph}, the text at {edge}");
}

#[test]
fn a_clipping_ancestor_cuts_text_below_it() {
    let clipping_frame = r#"
        Owner:SetHeight(20); Owner:SetClipsChildren(true)
    "#;
    let scroll_frame = r#"
        local scroll = CreateFrame("ScrollFrame", "Scroll", UIParent)
        scroll:SetSize(200, 20); scroll:SetPoint("CENTER")
        Owner:ClearAllPoints(); scroll:SetScrollChild(Owner)
    "#;
    for (setup, clipper) in [(clipping_frame, "Owner"), (scroll_frame, "Scroll")] {
        let env = env();
        env.set_font_system(Rc::new(RefCell::new(fixed_fonts())));
        env.exec(FIVE_LINES).unwrap();
        env.exec(setup).unwrap();
        let (glyph, edge) = bottoms(&env, clipper, clipper);
        assert!(glyph <= edge, "{clipper}: glyphs end at {glyph}, {edge}");
    }
}

/// The frame `Owner` with the FontString `Text` of two lines in their own
/// height, anchored by its top.
const TWO_LINES: &str = r#"
    local owner = CreateFrame("Frame", "Owner", UIParent)
    owner:SetSize(200, 200); owner:SetPoint("CENTER")
    local fs = owner:CreateFontString("Text", "ARTWORK")
    fs:SetFont("Fonts\\FRIZQT__.TTF", 14, "")
    fs:SetPoint("TOPLEFT")
    fs:SetSize(200, 28)
    fs:SetJustifyV("TOP")
    fs:SetText("H\nH")
"#;

// Answer 214: with height 20 and lines of 14, line 3 would start at 28, so it
// is not laid out and there are no dots. justifyV places the block of two
// lines, 28 high, on the rectangle.
#[test]
fn max_lines_lays_out_the_lines_that_start_inside_the_height() {
    let env = env();
    use_fonts(&env);
    env.exec(TWO_LINES).unwrap();
    let natural = glyphs(&env, "Owner");
    assert_eq!(natural.len(), 8, "one quad for each of two H");
    env.exec(r#"Text:SetHeight(20); Text:SetMaxLines(3); Text:SetText("H\nH\nH")"#)
        .unwrap();
    env.exec("assert(not Text:IsTruncated())").unwrap();
    // Offsets from the top of the rectangle, in tenths: 8 below, 4 above and
    // below, 8 above.
    for (justify, shift) in [("TOP", 0), ("MIDDLE", -40), ("BOTTOM", -80)] {
        env.exec(&format!("Text:SetJustifyV('{justify}')")).unwrap();
        let shifted: Vec<_> = natural.iter().map(|&[x, y]| [x, y + shift]).collect();
        assert_eq!(glyphs(&env, "Owner"), shifted, "{justify}");
    }
    // The same height from two anchors.
    env.exec(
        r#"
        Text:SetJustifyV("TOP"); Text:SetHeight(0)
        Text:SetPoint("BOTTOMLEFT", Owner, "TOPLEFT", 0, -20)
        "#,
    )
    .unwrap();
    assert_eq!(glyphs(&env, "Owner"), natural, "two anchors");
}

// Answer 214 is strict: line 3 starts at 2 x 14 = 28, so a height of 28 does
// not lay it out. A 7 pt font at text scale 2 gives the same lines.
#[test]
fn a_line_that_starts_at_the_height_is_not_laid_out() {
    let env = env();
    use_fonts(&env);
    env.exec(TWO_LINES).unwrap();
    env.exec(r#"Text:SetMaxLines(3); Text:SetText("H\nH\nH")"#)
        .unwrap();
    let scaled = r#"Text:SetFont("Fonts\\FRIZQT__.TTF", 7, ""); Text:SetTextScale(2)"#;
    for setup in ["", scaled] {
        env.exec(setup).unwrap();
        for (height, lines) in [(28.0, 2), (28.5, 3)] {
            env.exec(&format!("Text:SetHeight({height})")).unwrap();
            let quads = glyphs(&env, "Owner").len() / 4;
            assert_eq!(quads, lines, "height {height}, {setup}");
        }
    }
}

// Answer 216 (b): the line counter reads the width only, and with `maxLines`
// the string height ignores the region height.
#[test]
fn the_region_height_limits_neither_line_count_nor_string_height_with_max_lines() {
    let env = env();
    use_fonts(&env);
    env.exec(
        r#"
        local fs = UIParent:CreateFontString(nil, "ARTWORK")
        fs:SetFont("Fonts\\FRIZQT__.TTF", 14, "")
        fs:SetPoint("CENTER")
        fs:SetSize(200, 20)
        fs:SetMaxLines(3)
        for _, case in ipairs({ { "H\nH\nH", 3 }, { "H\nH\nH\nH\nH", 5 } }) do
            fs:SetText(case[1])
            assert(fs:GetNumLines() == case[2], "lines " .. fs:GetNumLines())
            assert(math.abs(fs:GetStringHeight() - 42) < .001, fs:GetStringHeight())
        end
        "#,
    )
    .unwrap();
}

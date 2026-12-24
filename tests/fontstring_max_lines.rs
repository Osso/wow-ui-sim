//! A FontString's line limit: XML template, own attribute, `SetMaxLines`, the
//! number of lines drawn, and `IsTruncated()`.
#![cfg(feature = "gui")]

use sim_gui::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::font::WowFontSystem;
use wow_ui_sim::render::glyph::GlyphAtlas;
use wow_ui_sim::render::shader::GLYPH_ATLAS_TEX_INDEX;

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

/// Every drawn line holds one `A`, so each line adds one top and one bottom edge.
fn drawn_lines(env: &WowLuaEnv, owner: &str) -> usize {
    let (mut fonts, mut atlas) = (WowFontSystem::new_without_casc(), GlyphAtlas::new());
    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
    let buckets = state.get_strata_buckets().expect("render buckets").clone();
    let batch = build_quad_batch_for_registry(
        RegistryQuadBatchParams::new(&state.widgets, (1024.0, 768.0), &buckets)
            .root_name(Some(owner))
            .text_ctx(Some((&mut fonts, &mut atlas))),
    );
    let edges: BTreeSet<i64> = batch
        .vertices
        .iter()
        .filter(|vertex| vertex.tex_index == GLYPH_ATLAS_TEX_INDEX)
        .map(|vertex| (vertex.position[1] * 10.0).round() as i64)
        .collect();
    edges.len() / 2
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

// Answer 203 (c).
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
        height(1, "a line limit")
        fs:SetMaxLines(0)
        fs:SetHeight(2 * line + 1)
        height(2, "an explicit height")

        fs:SetMaxLines(1)
        fs:SetWordWrap(false)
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

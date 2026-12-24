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

// A Font object with its own line limit copies it; one without keeps it.
#[test]
fn a_font_object_copies_its_own_line_limit_only() {
    env()
        .exec(
            r#"
        local text = UIParent:CreateFontString(nil, "ARTWORK")
        text:SetMaxLines(3)
        local plain = CreateFont("PlainLimitFont")
        plain:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
        text:SetFontObject(plain)
        assert(text:GetMaxLines() == 3, "a font without a limit replaced it")

        local limited = CreateFont("OneLineLimitFont")
        limited:CopyFontObject(plain)
        if limited.SetMaxLines then
            limited:SetMaxLines(1)
            text:SetFontObject(limited)
            assert(text:GetMaxLines() == 1, "the link did not copy the limit")
            text:SetMaxLines(3)
            limited:SetTextColor(1, 0, 0)
            assert(text:GetMaxLines() == 1, "a later update did not copy the limit")
            limited:SetMaxLines(2)
            assert(text:GetMaxLines() == 2, "the new limit did not arrive")
        end
        "#,
        )
        .unwrap();
}

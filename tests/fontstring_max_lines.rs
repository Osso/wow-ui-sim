//! A FontString's line limit: XML template, own attribute, `SetMaxLines`, and
//! the number of lines drawn.
#![cfg(feature = "gui")]

use sim_gui::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
use std::collections::BTreeSet;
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

use super::*;
use wow_ui_sim::render::shader::GLYPH_ATLAS_TEX_INDEX;

/// The color of each glyph the SimpleHTML frame draws for `html`.
fn glyph_colors(html: &str) -> Vec<[u8; 4]> {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(&format!(
        "local page = CreateFrame('SimpleHTML', 'T4Html') page:SetText(\"{html}\")"
    ))
    .unwrap();
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("T4Html").unwrap();
    let mut batch = QuadBatch::new();
    let mut fonts = WowFontSystem::new_without_casc();
    let mut atlas = GlyphAtlas::new();
    let layout = layout_document(state.widgets.get(id).unwrap(), 300.0, &mut fonts);
    for block in &layout.blocks {
        let mut renderer = WidgetTextRenderer {
            batch: &mut batch,
            font_sys: &mut fonts,
            glyph_atlas: &mut atlas,
        };
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(300.0, block.height));
        emit_block(&mut renderer, block, bounds, (1.0, 1.0));
    }
    batch
        .vertices
        .chunks_exact(4)
        .filter(|quad| quad[0].tex_index == GLYPH_ATLAS_TEX_INDEX)
        .map(|quad| quad[0].color.map(|part| (part * 255.0).round() as u8))
        .collect()
}

#[test]
fn a_color_span_reaches_across_tags_and_line_breaks() {
    let colors = glyph_colors(
        "<html><body><p>AB|cffff0000<a href='x'>CD</a>EF<br/>GH|rIJ</p></body></html>",
    );
    let red: Vec<bool> = colors.iter().map(|c| *c == [255, 0, 0, 255]).collect();
    let expected = [
        false, false, true, true, true, true, true, true, false, false,
    ];
    assert_eq!(red, expected);
    assert_eq!(colors[0], colors[9], "the block color returns after `|r`");
}

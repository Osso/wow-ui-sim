use super::*;
use wow_ui_sim::render::shader::GLYPH_ATLAS_TEX_INDEX;

/// What the SimpleHTML frame `page` draws for `html` at width 300 after `style`, and the left
/// edge of its first link.
fn draw_styled(html: &str, style: &str) -> (QuadBatch, Option<f32>) {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(&format!(
        "local page = CreateFrame('SimpleHTML', 'T4Html') \
         {style} page:SetText(\"{html}\")"
    ))
    .unwrap();
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("T4Html").unwrap();
    let mut batch = QuadBatch::new();
    let mut fonts = WowFontSystem::new_without_casc();
    let mut atlas = GlyphAtlas::new();
    let rule = atlas.pixel_rule();
    let layout = layout_document(state.widgets.get(id).unwrap(), 300.0, &mut fonts, 1.0);
    for block in &layout.blocks {
        let mut renderer = WidgetTextRenderer {
            batch: &mut batch,
            font_sys: &mut fonts,
            glyph_atlas: &mut atlas,
        };
        let bounds = Rectangle::new(Point::new(0.0, block.y), Size::new(300.0, block.height));
        emit_block(&mut renderer, block, bounds, (1.0, 1.0, rule));
    }
    let link_left = layout.blocks.iter().find_map(|block| {
        let bounds = block_bounds(Rectangle::with_size(Size::new(300.0, 0.0)), block, 1.0);
        let links = block_link_rects(&mut fonts, &mut atlas, block, bounds, 1.0);
        links.first().map(|link| link.rect.x)
    });
    (batch, link_left)
}

fn draw(html: &str) -> (QuadBatch, Option<f32>) {
    draw_styled(html, "page:SetJustifyH('p', 'LEFT')")
}

/// The distinct glyph colors of `html` drawn with `style`.
fn drawn_colors(html: &str, style: &str) -> Vec<[f32; 4]> {
    let mut colors: Vec<_> = draw_styled(html, style)
        .0
        .vertices
        .iter()
        .filter(|vertex| vertex.tex_index == GLYPH_ATLAS_TEX_INDEX)
        .map(|vertex| vertex.color)
        .collect();
    colors.dedup();
    colors
}

/// Stock code names the text type "P" (`Blizzard_PlayerChoiceOptionBase.lua`).
#[test]
fn a_style_set_for_upper_case_p_is_drawn() {
    let colors = drawn_colors("text", "page:SetTextColor('P', 1, 0, 0, 1)");
    assert_eq!(colors, [[1.0, 0.0, 0.0, 1.0]]);
    let left = |justify: &str| {
        let style = format!("page:SetJustifyH('P', '{justify}')");
        draw_styled("|Hx:1|hlink|h", &style).1.unwrap()
    };
    assert!(left("LEFT") < left("CENTER") && left("CENTER") < left("RIGHT"));
}

/// Clean-room answer 251, B2: a text type without a font is drawn in the whole
/// style of "p"; with a font it is drawn in its own style only.
#[test]
fn a_heading_without_a_font_is_drawn_in_the_style_of_p() {
    let html = "<html><body><h1>A</h1></body></html>";
    let color = "page:SetTextColor('p', 0, 1, 0, 1) page:SetTextColor('h1', 1, 0, 0, 1)";
    assert_eq!(drawn_colors(html, color), [[0.0, 1.0, 0.0, 1.0]]);
    let font = r"page:SetFont('h1', [[Fonts\FRIZQT__.TTF]], 14, '')";
    let own = format!("{color} {font}");
    assert_eq!(drawn_colors(html, &own), [[1.0, 0.0, 0.0, 1.0]]);
    let only_p = format!("page:SetTextColor('p', 0, 1, 0, 1) {font}");
    assert_eq!(drawn_colors(html, &only_p), [[1.0; 4]]);
}

/// The color of each glyph the SimpleHTML frame draws for `html`.
fn glyph_colors(html: &str) -> Vec<[u8; 4]> {
    draw(html)
        .0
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

/// Width and height of the one quad that draws a texture named `name`.
fn icon_size(batch: &QuadBatch, name: &str) -> (f32, f32) {
    let request = batch
        .texture_requests
        .iter()
        .find(|request| request.path.contains(name))
        .unwrap();
    let start = request.vertex_start as usize;
    let quad = &batch.vertices[start..start + 4];
    let span = |axis: usize| {
        let at = quad.iter().map(|vertex| vertex.position[axis]);
        at.clone().fold(f32::MIN, f32::max) - at.fold(f32::MAX, f32::min)
    };
    (span(0), span(1))
}

#[test]
fn inline_icons_are_drawn_and_links_follow_them() {
    let tall = r"|TInterface\\Icons\\Tall:40|t";
    let (batch, link_left) = draw(&format!("<p>{tall}<a href='x'>go</a></p>"));
    assert_eq!(icon_size(&batch, "Tall"), (40.0, 40.0));
    let left = link_left.unwrap();
    assert!((left - 40.0).abs() < 1.0, "{left}");
}

#[test]
fn a_block_with_only_an_icon_is_kept() {
    let tall = r"|TInterface\\Icons\\Tall:40|t";
    let (batch, _) = draw(&format!("<p>{tall}</p><p>a</p>"));
    assert_eq!(icon_size(&batch, "Tall"), (40.0, 40.0));
    let text_top = batch
        .vertices
        .iter()
        .filter(|vertex| vertex.tex_index == GLYPH_ATLAS_TEX_INDEX)
        .map(|vertex| vertex.position[1])
        .fold(f32::MAX, f32::min);
    assert!(text_top >= 40.0, "{text_top}");
}

use super::*;
use wow_ui_sim::render::shader::GLYPH_ATLAS_TEX_INDEX;

/// What the SimpleHTML frame `page` draws for `html` after `style`.
fn draw_styled(html: &str, style: &str) -> (QuadBatch, Option<f32>) {
    draw_page(&format!("{style} page:SetText(\"{html}\")"))
}

/// What the SimpleHTML frame `page` draws at width 300 after `script`, and the left edge of its
/// first link.
fn draw_page(script: &str) -> (QuadBatch, Option<f32>) {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(&format!(
        "local page = CreateFrame('SimpleHTML', 'T4Html') {script}"
    ))
    .unwrap();
    draw_named_page(&env)
}

/// What the SimpleHTML frame `T4Html` of `env` draws, as [`draw_page`].
fn draw_named_page(env: &wow_ui_sim::lua_api::WowLuaEnv) -> (QuadBatch, Option<f32>) {
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("T4Html").unwrap();
    let mut batch = QuadBatch::new();
    let mut fonts = WowFontSystem::new_without_casc();
    let mut atlas = GlyphAtlas::new();
    let grid = atlas_grid(&atlas, 1.0);
    let layout = layout_document(state.widgets.get(id).unwrap(), 300.0, &mut fonts, grid);
    for block in &layout.blocks {
        let mut renderer = WidgetTextRenderer {
            batch: &mut batch,
            font_sys: &mut fonts,
            glyph_atlas: &mut atlas,
        };
        let bounds = Rectangle::new(Point::new(0.0, block.y), Size::new(300.0, block.height));
        emit_block(&mut renderer, block, bounds, (1.0, 1.0, grid));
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
    batch_colors(&draw_styled(html, style).0)
}

fn batch_colors(batch: &QuadBatch) -> Vec<[f32; 4]> {
    let mut colors: Vec<_> = batch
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

/// `OpenMailBodyText` (`MailFrame.xml:989`) gets its color only from the Font
/// object that its XML FontString inherits.
#[test]
fn text_is_drawn_in_the_color_of_the_font_that_the_xml_inherits() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let xml = r#"<Ui>
        <Font name="T4LetterFont" font="Fonts\FRIZQT__.TTF" height="15"><Color r="1" g="0" b="0"/></Font>
        <SimpleHTML name="T4Html"><FontString inherits="T4LetterFont" justifyH="LEFT"/></SimpleHTML>
    </Ui>"#;
    std::fs::write(folder.path().join("letter.xml"), xml).unwrap();
    let toc = folder.path().join("T4Letter.toc");
    std::fs::write(&toc, "letter.xml\n").unwrap();
    let loaded = wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    env.exec("T4Html:SetText('Dear child,')").unwrap();
    assert_eq!(batch_colors(&draw_named_page(&env).0), [RED]);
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

const WHITE: [f32; 4] = [1.0; 4];
const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const GREEN: [f32; 4] = [0.0, 1.0, 0.0, 1.0];
const RED_SHADOW: &str = "page:SetShadowColor('p', 1, 0, 0, 1) page:SetShadowOffset('p', 1, -1)";

/// Clean-room answer 443, A: a block has the shadow of the style it is drawn in.
#[test]
fn a_heading_has_the_shadow_of_the_style_it_is_drawn_in() {
    let html = "<html><body><h1>A</h1></body></html>";
    let shadows = format!(
        "{RED_SHADOW} page:SetShadowColor('h1', 0, 1, 0, 1) page:SetShadowOffset('h1', 1, -1)"
    );
    assert_eq!(drawn_colors(html, &shadows), [RED, WHITE]);
    let font = r"page:SetFont('h1', [[Fonts\FRIZQT__.TTF]], 14, '')";
    let own = format!("{shadows} {font}");
    assert_eq!(drawn_colors(html, &own), [GREEN, WHITE]);
    let only_p = format!("{RED_SHADOW} {font}");
    assert_eq!(drawn_colors(html, &only_p), [WHITE]);
}

/// Clean-room answer 443, B.
#[test]
fn a_shadow_needs_an_offset_and_a_visible_color() {
    let color = "page:SetShadowColor('p', 1, 0, 0, 1)";
    assert_eq!(drawn_colors("A", color), [WHITE]);
    let offset = "page:SetShadowOffset('p', 1, -1)";
    assert_eq!(drawn_colors("A", offset), [WHITE]);
}

/// Clean-room answer 443, C: links and `|c` text have the shadow color of the
/// style, also in a block with an icon, and the icon has no shadow.
#[test]
fn a_shadow_covers_links_and_colored_text_but_no_icon() {
    let marked = "<p>A<a href='x'>B</a>|cff00ff00C|r</p>";
    assert_eq!(drawn_colors(marked, RED_SHADOW), [RED, WHITE, GREEN]);
    let with_icon = r"<p>|cff00ff00C|r|TInterface\\Icons\\Tall:40|t</p>";
    let (batch, _) = draw_styled(with_icon, RED_SHADOW);
    assert_eq!(batch_colors(&batch), [RED, GREEN]);
    let icon_vertices = batch
        .vertices
        .iter()
        .filter(|vertex| vertex.tex_index != GLYPH_ATLAS_TEX_INDEX);
    assert_eq!(icon_vertices.count(), 4);
}

/// Clean-room answer 443, E.
#[test]
fn a_shadow_set_after_the_text_is_drawn() {
    let text = "page:SetText('<html><body><h1>A</h1></body></html>')";
    let (batch, _) = draw_page(&format!("{text} {RED_SHADOW}"));
    assert_eq!(batch_colors(&batch), [RED, WHITE]);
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

/// The font is 14 high and the window 4:3: 40 * 14 / (14 * 0.8) = 50.
fn assert_tall_icon(batch: &QuadBatch) {
    let (width, height) = icon_size(batch, "Tall");
    assert!((width - 50.0).abs() < 0.01, "{width}");
    assert!((height - 50.0).abs() < 0.01, "{height}");
}

#[test]
fn inline_icons_are_drawn_and_links_follow_them() {
    let tall = r"|TInterface\\Icons\\Tall:40|t";
    let (batch, link_left) = draw(&format!("<p>{tall}<a href='x'>go</a></p>"));
    assert_tall_icon(&batch);
    let left = link_left.unwrap();
    assert!((left - 50.0).abs() < 1.0, "{left}");
}

#[test]
fn a_block_with_only_an_icon_is_kept() {
    let tall = r"|TInterface\\Icons\\Tall:40|t";
    let (batch, _) = draw(&format!("<p>{tall}</p><p>a</p>"));
    assert_tall_icon(&batch);
    let text_top = batch
        .vertices
        .iter()
        .filter(|vertex| vertex.tex_index == GLYPH_ATLAS_TEX_INDEX)
        .map(|vertex| vertex.position[1])
        .fold(f32::MAX, f32::min);
    assert!(text_top >= 49.99, "{text_top}");
}

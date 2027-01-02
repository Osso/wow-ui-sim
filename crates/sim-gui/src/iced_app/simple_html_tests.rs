//! H1 consumer tests. Cache files are inputs, never edited; no native oracle.
use super::test_support::build_test_app;
#[cfg(feature = "client-retail")]
use super::test_support::rebuild_hittable_cache;
use super::*;
#[cfg(feature = "client-retail")]
use crate::iced_app::simple_html_render::{atlas_grid, block_bounds, block_link_rects};
#[cfg(feature = "client-retail")]
use crate::render::glyph::SpanRect;
use crate::render::{GlyphAtlas, QuadBatch, WowFontSystem};
use iced::{Point, Rectangle, Size};
#[cfg(feature = "client-retail")]
use wow_ui_sim::lua_api::simple_html::layout::layout_document;
use wow_ui_sim::screen::ScreenKind;

fn cached_source(profile: &str, relative: &str) -> String {
    // Production cache root (`%LOCALAPPDATA%`-based on Windows), not a POSIX home path.
    let root = wow_ui_sim::blizzard_ui_sync::default_cache_root_path().unwrap_or_else(|error| {
        panic!("Blizzard UI cache root unavailable: {error}; run `wow-cli casc sync-blizzard-ui`")
    });
    let path = root.join(profile).join(relative);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn load_consumer(app: &App, retail: bool) {
    let env = app.env.borrow();
    // Supplied dependency fixtures, not replacements for the consumer functions.
    env.exec(
        r#"
        for _, entry in ipairs({
            {"ItemTextFontNormal", 12}, {"UserScaledFontGlueNormalLarge", 24},
            {"UserScaledFontGlueHighlight", 18}
        }) do
            local font = CreateFont(entry[1]); font:SetFont("Fonts\\FRIZQT__.TTF", entry[2])
        end
        NarrationHTMLMixin = {}
        h1Calls = {}
        LaunchURL = function(link) table.insert(h1Calls, link) end
    "#,
    )
    .unwrap();
    let (profile, path) = if retail {
        ("retail", "AddOns/Blizzard_StaticPopup_Glue/GlueDialog.xml")
    } else {
        ("wrath", "FrameXML/ItemTextFrame.xml")
    };
    let source = cached_source(profile, path);
    // Execute the original region declaration, including its fonts and callback.
    let start = source
        .find("<SimpleHTML ")
        .expect("original SimpleHTML region");
    let end = start + source[start..].find("</SimpleHTML>").unwrap() + "</SimpleHTML>".len();
    let fragment = &source[start..end];
    let xml = format!(
        "<Ui><Frame name=\"UserScaledFrameTemplate\" virtual=\"true\"/><Frame name=\"H1FixtureRoot\"><Frames>{fragment}</Frames></Frame></Ui>"
    );
    let temp = tempfile::tempdir().unwrap();
    let xml_path = temp.path().join("consumer.xml");
    std::fs::write(&xml_path, xml).unwrap();
    let toc_path = temp.path().join("H1Fixture.toc");
    std::fs::write(&toc_path, "## AllowLoad: Both\nconsumer.xml\n").unwrap();
    let loaded = wow_ui_sim::loader::load_addon(&env.loader_env(), &toc_path).unwrap();
    assert!(
        loaded.warnings.is_empty(),
        "fixture XML: {:?}",
        loaded.warnings
    );
    // The Retail region has a parentKey only, so it gets no global name.
    let child = if retail {
        "H1FixtureRoot.HtmlText"
    } else {
        "ItemTextPageText"
    };
    env.exec(&format!(
        "H1HTML = assert({child}, 'original SimpleHTML child must be instantiated')"
    ))
    .unwrap();
    env.exec(
        r#"
        H1FixtureRoot:SetAllPoints(UIParent)
        H1HTML:ClearAllPoints(); H1HTML:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
        H1HTML:SetSize(270, 304); H1HTML:Show(); H1HTML:EnableMouse(true)
        -- A heading without a font is drawn in the whole style of "p".
        for _, heading in ipairs({"h1", "h2", "h3"}) do
            if not H1HTML:GetFont(heading) then
                H1HTML:SetFont(heading, "Fonts\\FRIZQT__.TTF", 14, "")
            end
        end
        H1HTML:SetTextColor("h1", 1, 0, 0)
        H1HTML:SetTextColor("h2", 0, 0, 1)
        H1HTML:SetTextColor("h3", 1, 1, 0)
        H1HTML:SetTextColor("p", 0, 1, 0)
    "#,
    )
    .unwrap();
    if !retail {
        // Original ITEM_TEXT_READY handler: ItemTextFrame.lua:37-94, SetText :41-43.
        env.exec(&cached_source("wrath", "FrameXML/ItemTextFrame.lua"))
            .unwrap();
        env.exec(r#"
            ItemTextPageText = H1HTML
            for _, name in ipairs({"ItemTextFrame", "ItemTextScrollFrame", "ItemTextCurrentPage",
                "ItemTextStatusBar", "ItemTextPrevPageButton", "ItemTextNextPageButton",
                "ItemTextMaterialTopLeft", "ItemTextMaterialTopRight", "ItemTextMaterialBotLeft",
                "ItemTextMaterialBotRight"}) do _G[name] = CreateFrame("Frame", name, UIParent) end
            ItemTextScrollFrameScrollBar = CreateFrame("Slider", nil, UIParent)
            ItemTextGetCreator = function() return nil end
            ItemTextGetText = function() return '<h1>Title</h1><p>First paragraph</p><h2>Section</h2><p>Last paragraph</p>' end
            ItemTextGetPage = function() return 1 end
            ItemTextHasNextPage = function() return false end
            ItemTextGetMaterial = function() return 'Parchment' end
            ShowUIPanel = function(frame) frame:Show() end
            ItemTextFrame_OnEvent(ItemTextFrame, "ITEM_TEXT_READY")
        "#).unwrap();
    }
}

fn simple_html_id(widgets: &wow_ui_sim::widget::WidgetRegistry) -> u64 {
    widgets
        .iter_ids()
        .find(|id| {
            widgets.get(*id).unwrap().widget_type == wow_ui_sim::widget::WidgetType::SimpleHTML
        })
        .expect("original SimpleHTML widget")
}

fn rendered_html(app: &App) -> QuadBatch {
    let env = app.env.borrow();
    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
    let id = simple_html_id(&state.widgets);
    let widget = state.widgets.get(id).unwrap();
    let rect = widget.layout_rect.unwrap();
    let mut batch = QuadBatch::new();
    let mut fonts = app.font_system.borrow_mut();
    let mut atlas = GlyphAtlas::new();
    crate::iced_app::quad_builders::emit_frame_quads(
        &mut batch,
        &mut Some((&mut fonts, &mut atlas)),
        crate::iced_app::quad_builders::FrameQuadEmit {
            id,
            widget,
            bounds: Rectangle::new(
                Point::new(rect.x, rect.y),
                Size::new(rect.width, rect.height),
            ),
            clip_bounds: None,
            hovered_frame: None,
            message_frames: None,
            tooltip_data: None,
            quest_blobs: None,
            unit_pins: None,
            registry: &state.widgets,
            elapsed_secs: 0.0,
            eff_alpha: 1.0,
        },
    );
    batch
}

/// The vertical middle of each glyph with `color`, sorted from top to bottom.
#[cfg(feature = "client-wrath")]
fn glyph_middles(batch: &QuadBatch, color: [f32; 4]) -> Vec<f32> {
    let mut middles: Vec<f32> = batch
        .vertices
        .chunks_exact(4)
        .filter(|quad| {
            quad[0].tex_index == crate::render::shader::GLYPH_ATLAS_TEX_INDEX
                && quad[0].color == color
        })
        .map(|quad| quad.iter().map(|vertex| vertex.position[1]).sum::<f32>() / 4.0)
        .collect();
    middles.sort_by(f32::total_cmp);
    middles
}

#[cfg(feature = "client-retail")]
fn glyph_colors(batch: &QuadBatch) -> Vec<[f32; 4]> {
    let mut colors: Vec<_> = batch
        .vertices
        .iter()
        .filter(|v| v.tex_index == crate::render::shader::GLYPH_ATLAS_TEX_INDEX)
        .map(|v| v.color)
        .collect();
    colors.dedup();
    colors
}

fn color_span(batch: &QuadBatch, color: [f32; 4]) -> (f32, f32) {
    let ys: Vec<_> = batch
        .vertices
        .iter()
        .filter(|v| v.tex_index == crate::render::shader::GLYPH_ATLAS_TEX_INDEX && v.color == color)
        .map(|v| v.position[1])
        .collect();
    assert!(!ys.is_empty(), "missing configured block color {color:?}");
    (
        ys.iter().copied().fold(f32::INFINITY, f32::min),
        ys.iter().copied().fold(f32::NEG_INFINITY, f32::max),
    )
}

#[cfg(feature = "client-wrath")]
#[test]
fn h1_wrath_original_item_text_preserves_block_geometry() {
    let mut app = build_test_app(ScreenKind::Game);
    app.font_system = std::rc::Rc::new(std::cell::RefCell::new(WowFontSystem::new_without_casc()));
    app.env
        .borrow()
        .set_font_system(std::rc::Rc::clone(&app.font_system));
    load_consumer(&app, false);
    let batch = rendered_html(&app);
    let heading = color_span(&batch, [1.0, 0.0, 0.0, 1.0]);
    let body = color_span(&batch, [0.0, 1.0, 0.0, 1.0]);
    let section = color_span(&batch, [0.0, 0.0, 1.0, 1.0]);
    assert!(heading.1 < body.0);
    assert!(section.0 > heading.1 && section.1 < body.1);
    // A line is as high as its font size, so a descender ("p") may reach into the next line:
    // the middle of a glyph tells its line.
    let section_middles = glyph_middles(&batch, [0.0, 0.0, 1.0, 1.0]);
    let (first, last) = (
        section_middles[0],
        section_middles[section_middles.len() - 1],
    );
    let heading_middles = glyph_middles(&batch, [1.0, 0.0, 0.0, 1.0]);
    let body_middles = glyph_middles(&batch, [0.0, 1.0, 0.0, 1.0]);
    assert!(
        body_middles
            .iter()
            .all(|&middle| middle < first || middle > last),
        "no paragraph glyph may stand in the line of the header between the paragraphs"
    );
    let height: f32 = app
        .env
        .borrow()
        .eval("return H1HTML:GetContentHeight()")
        .unwrap();
    assert!(
        height >= body_middles[body_middles.len() - 1] - heading_middles[0],
        "the content height holds the lines from the first to the last"
    );
    app.env.borrow().exec("H1HTML:SetWidth(45)").unwrap();
    let narrow: f32 = app
        .env
        .borrow()
        .eval("return H1HTML:GetContentHeight()")
        .unwrap();
    assert!(
        narrow > height,
        "content height must track wrapping of separate blocks"
    );
}

#[cfg(feature = "client-retail")]
fn click(app: &mut App, point: Point) {
    app.handle_mouse_down(point);
    app.handle_mouse_up(point);
}

#[cfg(feature = "client-retail")]
#[test]
fn h1_retail_original_glue_callback_from_wrapped_link_glyphs() {
    let mut app = build_test_app(ScreenKind::Login);
    app.font_system = std::rc::Rc::new(std::cell::RefCell::new(WowFontSystem::new_without_casc()));
    app.env
        .borrow()
        .set_font_system(std::rc::Rc::clone(&app.font_system));
    load_consumer(&app, true);
    app.env.borrow().exec(r#"
        H1HTML:SetWidth(90)
        H1HTML:SetText('<h1>Title</h1><p><a href="h1:inert">First second third fourth fifth sixth</a></p><h2>Section</h2><h3>End</h3>')
        H1HTML:HookScript("OnHyperlinkClick", function(self, link, text, button)
            h1Payload = {self == H1HTML, link, text, button}
        end)
    "#).unwrap();
    rebuild_hittable_cache(&app);
    let batch = rendered_html(&app);
    let heading = color_span(&batch, [1.0, 0.0, 0.0, 1.0]);
    // The XML of the region gives its links this color and brackets: `|cff06ff07|H%s|h[%s]|h|r`.
    let link_color = glyph_colors(&batch)
        .into_iter()
        .find(|color| color.map(|part| (part * 255.0).round() as u8) == [6, 255, 7, 255])
        .expect("link glyphs in the color of the XML");
    let body = color_span(&batch, link_color);
    let section = color_span(&batch, [0.0, 0.0, 1.0, 1.0]);
    let end = color_span(&batch, [1.0, 1.0, 0.0, 1.0]);
    assert!(heading.1 < body.0 && body.1 < section.0 && section.1 < end.0);
    assert!(
        heading.1 - heading.0 > section.1 - section.0,
        "original XML font roles must affect glyph geometry"
    );
    let quads: Vec<_> = batch
        .vertices
        .chunks_exact(4)
        .filter(|q| q[0].color == link_color)
        .map(|q| {
            Point::new(
                (q[0].position[0] + q[2].position[0]) / 2.0,
                (q[0].position[1] + q[2].position[1]) / 2.0,
            )
        })
        .collect();
    assert!(
        quads.iter().any(|p| p.y > quads[0].y + 24.0),
        "link must wrap"
    );
    let html_id = simple_html_id(&app.env.borrow().state().borrow().widgets);
    assert_eq!(
        app.hit_test_mouse_button(quads[0], "LeftButton", true),
        Some(html_id),
        "original region must participate in actual mouse routing"
    );
    // Every emitted link glyph must be clickable, including continuation lines.
    for point in &quads {
        click(&mut app, *point);
    }
    let count: i64 = app.env.borrow().eval("return #h1Calls").unwrap();
    assert_eq!(count, i64::try_from(quads.len()).unwrap());
    let payload: (bool, String, String, String) = app
        .env
        .borrow()
        .eval("return h1Payload[1], h1Payload[2], h1Payload[3], h1Payload[4]")
        .unwrap();
    assert_eq!(
        payload,
        (
            true,
            "h1:inert".into(),
            "|cff06ff07|Hh1:inert|h[First second third fourth fifth sixth]|h|r".into(),
            "LeftButton".into()
        )
    );
    click(&mut app, Point::new(109.0, body.1 + 2.0));
    click(&mut app, Point::new(25.0, heading.0 + 2.0));
    app.env
        .borrow()
        .exec("H1HTML:SetHyperlinksEnabled(false)")
        .unwrap();
    click(&mut app, quads[0]);
    app.env
        .borrow()
        .exec("H1HTML:SetHyperlinksEnabled(true); H1HTML:SetText('<p>replacement</p>')")
        .unwrap();
    click(&mut app, quads[0]);
    assert_eq!(
        app.env.borrow().eval::<i64>("return #h1Calls").unwrap(),
        count
    );
}

/// `NativeLink` with `text`, at the TOPLEFT of the screen; `linkCalls` records
/// its hyperlink scripts.
#[cfg(feature = "client-retail")]
fn native_link_app(text: &str) -> App {
    let mut app = build_test_app(ScreenKind::Login);
    app.font_system = std::rc::Rc::new(std::cell::RefCell::new(WowFontSystem::new_without_casc()));
    app.env
        .borrow()
        .set_font_system(std::rc::Rc::clone(&app.font_system));
    app.env
        .borrow()
        .exec(&format!(
            r##"
            NativeLink = CreateFrame("SimpleHTML", nil, UIParent)
            NativeLink:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
            NativeLink:SetSize(270, 100)
            NativeLink:EnableMouse(true)
            NativeLink:SetText([[{text}]])
            linkCalls = {{}}
            for _, name in ipairs({{"OnHyperlinkEnter", "OnHyperlinkClick", "OnHyperlinkLeave"}}) do
                NativeLink:SetScript(name, function(_, ...)
                    linkCalls[#linkCalls + 1] = {{name, select("#", ...), ...}}
                end)
            end
        "##
        ))
        .unwrap();
    rebuild_hittable_cache(&app);
    app
}

#[cfg(feature = "client-retail")]
fn link_call_count(app: &App) -> i64 {
    app.env.borrow().eval("return #linkCalls").unwrap()
}

/// The link of the only block of `NativeLink`: its rectangle on the screen, and
/// the room to the left and to the right of it in the frame.
#[cfg(feature = "client-retail")]
fn only_link(app: &App) -> (Rectangle, f32, f32) {
    let (links, document, _, _) = block_links(app, 0);
    assert_eq!(links.len(), 1);
    let link = links[0].rect;
    let right = document.x + document.width - (link.x + link.width);
    (link, link.x - document.x, right)
}

/// Raw `|H` markup, with no `<a href>`, is a link with the native script
/// arguments. Plain text takes the CENTER of the style (answer 251).
#[cfg(feature = "client-retail")]
#[test]
fn a_native_hyperlink_runs_enter_click_and_leave() {
    let mut app = native_link_app("|Htype:data|h[text]|h");
    let (link, left, right) = only_link(&app);
    assert!(left > 50.0 && (left - right).abs() < 1.5, "{left} {right}");

    let beside_link = Point::new(23.0, 25.0);
    app.handle_mouse_move(beside_link);
    click(&mut app, beside_link);
    assert_eq!(link_call_count(&app), 0, "the text is not at the left edge");

    app.handle_mouse_move(link.center());
    click(&mut app, link.center());
    app.handle_mouse_move(Point::new(250.0, 90.0));

    let calls: String = app
        .env
        .borrow()
        .eval(
            r#"
            local out = {}
            for _, c in ipairs(linkCalls) do
                local fifth = type(c[5]) == "table" and c[5]:GetObjectType() or tostring(c[5])
                out[#out + 1] = table.concat(
                    {c[1], c[2], tostring(c[3]), tostring(c[4]), fifth}, " ")
            end
            return table.concat(out, ";")
        "#,
        )
        .unwrap();
    assert_eq!(
        calls,
        "OnHyperlinkEnter 7 type:data |Htype:data|h[text]|h FontString;\
         OnHyperlinkClick 8 type:data |Htype:data|h[text]|h LeftButton;\
         OnHyperlinkLeave 0 nil nil nil"
    );
    let (region_left, region_top, link_left, link_top): (f32, f32, f32, f32) = app
        .env
        .borrow()
        .eval(
            "local call = linkCalls[1] \
             return call[5]:GetLeft() - NativeLink:GetLeft(), \
             call[5]:GetTop() - NativeLink:GetTop(), call[6], call[7]",
        )
        .unwrap();
    assert!(region_left.abs() < 0.5 && region_top.abs() < 0.5);
    let (_, _, _, pixels) = block_links(&app, 0);
    assert!((link_left - left / pixels).abs() < 0.5, "{link_left}");
    assert_eq!(link_top, 0.0);
}

/// Answer 251: a block tag is LEFT, or its `align`.
#[cfg(feature = "client-retail")]
#[test]
fn a_link_is_clicked_where_its_block_tag_aligns_it() {
    let link = "|Htype:data|h[text]|h";
    let at_left = Point::new(23.0, 25.0);

    let mut app = native_link_app(&format!("<html><body><p>{link}</p></body></html>"));
    let (_, left, _) = only_link(&app);
    assert!(left.abs() < 1.5, "{left}");
    app.handle_mouse_move(at_left);
    click(&mut app, at_left);
    assert_eq!(link_call_count(&app), 2, "enter and click");

    let centered = format!("<html><body><p align=\"center\">{link}</p></body></html>");
    let mut app = native_link_app(&centered);
    let (rect, left, right) = only_link(&app);
    assert!(left > 50.0 && (left - right).abs() < 1.5, "{left} {right}");
    app.handle_mouse_move(at_left);
    click(&mut app, at_left);
    assert_eq!(link_call_count(&app), 0);
    app.handle_mouse_move(rect.center());
    click(&mut app, rect.center());
    assert_eq!(link_call_count(&app), 2, "enter and click");
}

/// The stock `OnHyperlinkEnter` handler puts the BOTTOMLEFT of its tooltip at
/// the right end and the top edge of the link, in the units of the frame.
#[cfg(feature = "client-retail")]
#[test]
fn stock_inline_hyperlink_enter_anchors_the_tooltip_at_the_link() {
    let mut app = build_test_app(ScreenKind::Login);
    app.font_system = std::rc::Rc::new(std::cell::RefCell::new(WowFontSystem::new_without_casc()));
    app.env
        .borrow()
        .set_font_system(std::rc::Rc::clone(&app.font_system));
    load_stock_hyperlink_handler(&app);
    create_tooltip_html(&app);
    rebuild_hittable_cache(&app);
    let (points, layout_links) = wrapped_link_points(&app);
    for (index, point) in points.into_iter().enumerate() {
        app.handle_mouse_move(point);
        let (x, y) = layout_links[index];
        let anchored: bool = app
            .env
            .borrow()
            .eval(&format!(
                "return math.abs(H196.tooltipFrame:GetLeft() - (H196:GetLeft() + {x})) < 0.5 \
                 and math.abs(H196.tooltipFrame:GetBottom() - (H196:GetTop() - {y})) < 0.5"
            ))
            .unwrap();
        assert!(anchored, "link {index}: tooltip BOTTOMLEFT at {x}, -{y}");
    }
    let shared: bool = app
        .env
        .borrow()
        .eval(
            "return H196Regions[1] == H196Regions[2] and H196:GetNumRegions() == 1 \
             and H196Regions[1]:GetObjectType() == 'FontString' and H196Link == 'type:two'",
        )
        .unwrap();
    assert!(shared, "one FontString for the two links of the block");
}

/// The unchanged stock function, without the rest of its file.
#[cfg(feature = "client-retail")]
fn load_stock_hyperlink_handler(app: &App) {
    let source = cached_source(
        "retail",
        "AddOns/Blizzard_UIPanelTemplates/Shared/UIPanelTemplatesShared.lua",
    );
    let start = source
        .find("function InlineHyperlinkFrame_OnEnter")
        .expect("stock handler");
    let end = start + source[start..].find("\nend").expect("end of handler") + "\nend".len();
    app.env.borrow().exec(&source[start..end]).unwrap();
}

#[cfg(feature = "client-retail")]
fn create_tooltip_html(app: &App) {
    app.env
        .borrow()
        .exec(
            r#"
            H196 = CreateFrame("SimpleHTML", nil, UIParent)
            H196:SetScale(2)
            H196:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
            H196:SetSize(200, 120)
            H196:EnableMouse(true)
            H196:SetText("<html><body><p>Head</p><p>Alpha beta gamma delta epsilon zeta "
                .. "eta theta |Htype:one|h[one]|h |Htype:two|h[two]|h</p></body></html>")
            H196.tooltipFrame = CreateFrame("GameTooltip", nil, H196)
            H196.tooltipFrame:SetSize(50, 20)
            H196.tooltipFrame.SetHyperlink = function(_, link) H196Link = link end
            H196Regions = {}
            H196:SetScript("OnHyperlinkEnter", function(self, link, text, region, ...)
                H196Regions[#H196Regions + 1] = region
                InlineHyperlinkFrame_OnEnter(self, link, text, region, ...)
            end)
        "#,
        )
        .unwrap();
}

/// A pointer position on each link, and the right end and top of the link in
/// the document. Both links are below the first line of the second block.
#[cfg(feature = "client-retail")]
fn wrapped_link_points(app: &App) -> (Vec<Point>, Vec<(f32, f32)>) {
    let (links, document, block, scale) = block_links(app, 1);
    assert_eq!(links.len(), 2);
    assert!(
        links[0].rect.y > block.y,
        "link must be below the top of its block"
    );
    links
        .iter()
        .map(|link| {
            let right = link.rect.x + link.rect.width - document.x;
            let top = link.rect.y - document.y;
            (link.rect.center(), (right / scale, top / scale))
        })
        .unzip()
}

/// The link rectangles of one block, the screen rectangles of the document and
/// of the block, and the pixels per UI unit of the frame.
#[cfg(feature = "client-retail")]
fn block_links(app: &App, index: usize) -> (Vec<SpanRect>, Rectangle, Rectangle, f32) {
    let env = app.env.borrow();
    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
    let widget = state.widgets.get(simple_html_id(&state.widgets)).unwrap();
    let rect = widget.layout_rect.unwrap();
    let scale = widget.effective_scale;
    let mut fonts = app.font_system.borrow_mut();
    let grid = atlas_grid(&app.glyph_atlas.borrow(), scale);
    let layout = layout_document(widget, rect.width / scale, &mut fonts, grid);
    let ui_scale = crate::render::texture::UI_SCALE;
    let screen = Rectangle::new(
        Point::new(rect.x * ui_scale, rect.y * ui_scale),
        Size::new(rect.width * ui_scale, rect.height * ui_scale),
    );
    let pixels = scale * ui_scale;
    let block = &layout.blocks[index];
    let bounds = block_bounds(screen, block, pixels);
    let mut atlas = app.glyph_atlas.borrow_mut();
    let links = block_link_rects(&mut fonts, &mut atlas, block, bounds, pixels);
    (links, screen, bounds, pixels)
}

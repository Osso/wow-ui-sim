//! Which hyperlink is under the pointer, on the layouts that draw the text, and
//! the hyperlink scripts.

use std::collections::HashMap;

use iced::{Point, Rectangle, Size};
use rilua::Val;
use wow_ui_sim::layout::{ScrollOffsetCache, apply_scroll_offsets};
use wow_ui_sim::lua_api::simple_html::TextStyle;
use wow_ui_sim::lua_api::simple_html::document::{Hyperlink, character_spans, hyperlinks};
use wow_ui_sim::lua_api::simple_html::layout::{DocumentLayout, frame_style, layout_document};
use wow_ui_sim::lua_api::simple_html::region::{
    BlockPlace, LineOwner, font_string_region, line_region,
};
use wow_ui_sim::lua_api::{SimState, WowLuaEnv};
use wow_ui_sim::render::glyph::SpanRect;
use wow_ui_sim::render::texture::UI_SCALE;
use wow_ui_sim::render::{GlyphAtlas, WowFontSystem, strip_wow_markup};
use wow_ui_sim::widget::{Frame, WidgetRegistry, WidgetType, hyperlink_receiver};

use super::message_frame_render::link_line_at;
use super::quad_builders::{fontstring_line_bounds, fontstring_span_rects};
use super::simple_html_render::{block_bounds, block_link_rects};
use super::view::hit_testing::ancestor_clips_contain;

/// The text systems that draw, which the hit test reads layouts from.
pub(super) struct TextLayouts<'a> {
    pub(super) fonts: &'a mut WowFontSystem,
    pub(super) atlas: &'a mut GlyphAtlas,
}

/// The systems that a hit test lays text out with.
pub(super) struct LinkSystems<'a> {
    pub(super) text: TextLayouts<'a>,
    pub(super) html: &'a mut LastHtmlLayout,
}

/// Everything that a SimpleHTML layout is made from.
#[derive(PartialEq)]
struct LayoutInputs {
    text: Option<String>,
    styles: Option<(String, HashMap<String, TextStyle>)>,
    frame_style: TextStyle,
    width: f32,
    px_per_unit: f32,
}

impl LayoutInputs {
    fn of(frame: &Frame, width: f32, px_per_unit: f32) -> Self {
        let data = frame.simple_html.as_ref();
        Self {
            text: frame.text.clone(),
            styles: data.map(|data| (data.hyperlink_format.clone(), data.text_styles.clone())),
            frame_style: frame_style(frame),
            width,
            px_per_unit,
        }
    }
}

/// The last SimpleHTML layout of the hit test: one only, so that pointer moves
/// over one frame do not shape its document again.
#[derive(Default)]
pub(crate) struct LastHtmlLayout(Option<(LayoutInputs, DocumentLayout)>);

impl LastHtmlLayout {
    fn of(
        &mut self,
        frame: &Frame,
        (width, px_per_unit): (f32, f32),
        fonts: &mut WowFontSystem,
    ) -> &DocumentLayout {
        let inputs = LayoutInputs::of(frame, width, px_per_unit);
        let kept = self.0.take().filter(|(last, _)| *last == inputs);
        let (_, layout) = self.0.insert(
            kept.unwrap_or_else(|| (inputs, layout_document(frame, width, fonts, px_per_unit))),
        );
        layout
    }
}

/// The FontString that holds a link.
#[derive(Clone, Copy)]
enum LinkRegion {
    FontString(u64),
    /// A line that `frame` draws itself.
    Line {
        frame: u64,
        owner: LineOwner,
        place: BlockPlace,
    },
}

impl LinkRegion {
    /// Stays the same while the line moves.
    fn key(self) -> (u64, usize) {
        match self {
            Self::FontString(id) => (id, 0),
            Self::Line { frame, place, .. } => (frame, place.index),
        }
    }
}

/// The region and the index of a link in it. A click needs a press and a release
/// with the same key (clean-room answer 199e).
pub(crate) type ClickKey = ((u64, usize), usize);

/// A link of one region, where the pointer is on it.
#[derive(Clone)]
struct RegionLink {
    region: LinkRegion,
    index: usize,
    target: String,
    text: String,
    /// Left, top, width and height of the line segment under the pointer, in the
    /// UI units of the region. Left and top are offsets from its TOPLEFT: right
    /// is positive, below the top is negative.
    rect: [f64; 4],
}

/// A hyperlink under the pointer.
#[derive(Clone)]
pub(crate) struct PointedLink {
    /// The frame under the pointer that draws the text or holds its FontString.
    pub(super) owner: u64,
    /// The frame that runs the scripts.
    receiver: u64,
    link: RegionLink,
}

/// The same link, wherever its text is now.
impl PartialEq for PointedLink {
    fn eq(&self, other: &Self) -> bool {
        let identity = |found: &Self| (found.receiver, found.click_key());
        identity(self) == identity(other)
            && self.link.target == other.link.target
            && self.link.text == other.link.text
    }
}

impl PointedLink {
    pub(super) fn click_key(&self) -> ClickKey {
        (self.link.region.key(), self.link.index)
    }

    /// Run `script` with the native arguments: link, text, `button` for a
    /// click, region and rectangle.
    pub(super) fn fire(&self, env: &WowLuaEnv, script: &str, button: Option<&str>) {
        let link = &self.link;
        let mut args = vec![env.lua_string(&link.target), env.lua_string(&link.text)];
        args.extend(button.map(|button| env.lua_string(button)));
        let region = match link.region {
            LinkRegion::FontString(id) => font_string_region(env, id),
            LinkRegion::Line {
                frame,
                owner,
                place,
            } => line_region(env, frame, owner, place),
        };
        match region {
            Ok(region) => args.push(region),
            Err(error) => {
                eprintln!("{} {script} has no region: {error}", self.receiver);
                return;
            }
        }
        args.extend(link.rect.map(Val::Num));
        fire(env, self.receiver, script, args);
    }

    pub(super) fn leave(&self, env: &WowLuaEnv) {
        fire(env, self.receiver, "OnHyperlinkLeave", Vec::new());
    }
}

fn fire(env: &WowLuaEnv, id: u64, script: &str, args: Vec<Val>) {
    if let Err(error) = env.fire_script_handler(id, script, args) {
        eprintln!("{id} {script} failed: {error}");
    }
}

/// The link at `pos` in the text of frame `id`, if a frame takes its scripts.
/// Frames without a receiver lay out nothing.
pub(super) fn link_in_frame(
    state: &SimState,
    id: u64,
    systems: &mut LinkSystems<'_>,
    pos: Point,
) -> Option<PointedLink> {
    let receiver = hyperlink_receiver(&state.widgets, id)?;
    let frame = state.widgets.get(id)?;
    let screen = screen_rect(&state.widgets, id)?;
    let link = html_link(frame, screen, systems, pos)
        .or_else(|| message_link(state, frame, screen, &mut systems.text, pos))
        .or_else(|| child_link(&state.widgets, frame, &mut systems.text, pos))?;
    Some(PointedLink {
        owner: id,
        receiver,
        link,
    })
}

fn screen_rect(widgets: &WidgetRegistry, id: u64) -> Option<Rectangle> {
    let rect = apply_scroll_offsets(widgets, id, widgets.get(id)?.layout_rect?);
    Some(Rectangle::new(
        Point::new(rect.x * UI_SCALE, rect.y * UI_SCALE),
        Size::new(rect.width * UI_SCALE, rect.height * UI_SCALE),
    ))
}

/// Screen units for one UI unit of `frame`.
fn unit_scale(frame: &Frame) -> f32 {
    frame.effective_scale.max(f32::EPSILON) * UI_SCALE
}

/// A link in the text blocks of a SimpleHTML frame.
fn html_link(
    frame: &Frame,
    screen: Rectangle,
    systems: &mut LinkSystems<'_>,
    pos: Point,
) -> Option<RegionLink> {
    if frame.widget_type != WidgetType::SimpleHTML || !screen.contains(pos) {
        return None;
    }
    let scale = unit_scale(frame);
    let text = &mut systems.text;
    let size = (screen.width / scale, text.atlas.line_px_per_unit() * scale);
    let layout = systems.html.of(frame, size, text.fonts);
    let (index, block, bounds) = (layout.blocks.iter().enumerate())
        .map(|(index, block)| (index, block, block_bounds(screen, block, scale)))
        .find(|(_, _, bounds)| bounds.contains(pos))?;
    let rects = block_link_rects(text.fonts, text.atlas, block, bounds, scale);
    let region = LinkRegion::Line {
        frame: frame.id,
        owner: LineOwner::HtmlBlock,
        place: BlockPlace {
            index,
            top: block.y,
            height: block.height,
        },
    };
    let origin = (bounds.position(), scale);
    region_link(region, &block.block.links, span_at(rects, pos)?, origin)
}

/// A link in the lines a MessageFrame draws.
fn message_link(
    state: &SimState,
    frame: &Frame,
    screen: Rectangle,
    text: &mut TextLayouts<'_>,
    pos: Point,
) -> Option<RegionLink> {
    if frame.widget_type != WidgetType::MessageFrame {
        return None;
    }
    let data = state.message_frames.get(&frame.id)?;
    let line = link_line_at(text, frame, data, screen, pos)?;
    let scale = unit_scale(frame);
    let region = LinkRegion::Line {
        frame: frame.id,
        owner: LineOwner::MessageLine,
        place: BlockPlace {
            index: line.slot,
            top: (line.bounds.y - screen.y) / scale,
            height: line.bounds.height / scale,
        },
    };
    let origin = (line.bounds.position(), scale);
    region_link(region, &line.links, span_at(line.rects, pos)?, origin)
}

/// A link in a FontString of `frame`, the last one first. A GameTooltip draws
/// its lines in another way and has no rectangles here.
fn child_link(
    widgets: &WidgetRegistry,
    frame: &Frame,
    text: &mut TextLayouts<'_>,
    pos: Point,
) -> Option<RegionLink> {
    if frame.widget_type == WidgetType::GameTooltip {
        return None;
    }
    let mut offsets = ScrollOffsetCache::default();
    frame.children.iter().rev().find_map(|&id| {
        let child = widgets.get(id)?;
        let shown = child.widget_type == WidgetType::FontString && child.visible;
        if !shown || !ancestor_clips_contain(widgets, id, pos, &mut offsets) {
            return None;
        }
        font_string_link(widgets, child, text, pos)
    })
}

fn font_string_link(
    widgets: &WidgetRegistry,
    child: &Frame,
    text: &mut TextLayouts<'_>,
    pos: Point,
) -> Option<RegionLink> {
    let screen = screen_rect(widgets, child.id)?;
    let ppu = text.atlas.line_px_per_unit();
    if !fontstring_line_bounds(child, screen, ppu).contains(pos) {
        return None;
    }
    let marked = child.text.as_deref().filter(|text| text.contains("|H"))?;
    let links = hyperlinks(marked);
    let spans = character_spans(&strip_wow_markup(marked), &links);
    let systems = (&mut *text.fonts, &mut *text.atlas);
    let (rects, cut_span) = fontstring_span_rects(systems, child, screen, &spans);
    let region = LinkRegion::FontString(child.id);
    let origin = (screen.position(), unit_scale(child));
    let mut link = region_link(region, &links, span_at(rects, pos)?, origin)?;
    // A cut link has no closing "|h": the click carries no text (answer 206).
    if cut_span == Some(link.index) {
        link.text.clear();
    }
    Some(link)
}

fn span_at(rects: Vec<SpanRect>, pos: Point) -> Option<SpanRect> {
    rects.into_iter().find(|found| found.rect.contains(pos))
}

/// The link of `hit`, with its rectangle from the region's TOPLEFT at `origin`
/// in units of `scale` screen units.
fn region_link(
    region: LinkRegion,
    links: &[Hyperlink],
    hit: SpanRect,
    (origin, scale): (Point, f32),
) -> Option<RegionLink> {
    let link = links.get(hit.span)?;
    let local = [
        hit.rect.x - origin.x,
        origin.y - hit.rect.y,
        hit.rect.width,
        hit.rect.height,
    ];
    Some(RegionLink {
        region,
        index: hit.span,
        target: link.target.clone(),
        text: link.text.clone(),
        rect: local.map(|value| f64::from(value / scale)),
    })
}

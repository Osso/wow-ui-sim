//! Resolve the pointer against the same shaped document used for emission, and
//! run the hyperlink scripts with the result.
use super::simple_html_render::{block_bounds, block_link_rects};
use iced::{Point, Rectangle, Size};
use rilua::Val;
use wow_ui_sim::LayoutRect;
use wow_ui_sim::lua_api::simple_html::layout::{LaidOutBlock, layout_document};
use wow_ui_sim::lua_api::simple_html::region::{BlockPlace, block_region};
use wow_ui_sim::lua_api::{SimState, WowLuaEnv};
use wow_ui_sim::render::{GlyphAtlas, WowFontSystem};
use wow_ui_sim::widget::{Frame, WidgetType};

/// A hyperlink under the pointer.
#[derive(Clone, PartialEq)]
pub(crate) struct PointedLink {
    frame: u64,
    target: String,
    text: String,
    block: BlockPlace,
    /// Left, top, width and height of the hit rectangle in the frame's UI
    /// units. Left and top are offsets from the TOPLEFT of the block's
    /// FontString: right is positive, below the top is negative.
    rect: [f64; 4],
}

impl PointedLink {
    /// Run `script` with the native arguments: link, text, `button` for a
    /// click, region and rectangle.
    pub(super) fn fire(&self, env: &WowLuaEnv, script: &str, button: Option<&str>) {
        let mut args = vec![env.lua_string(&self.target), env.lua_string(&self.text)];
        args.extend(button.map(|button| env.lua_string(button)));
        match block_region(env, self.frame, self.block) {
            Ok(region) => args.push(region),
            Err(error) => {
                eprintln!("SimpleHTML {} {script} has no region: {error}", self.frame);
                return;
            }
        }
        args.extend(self.rect.map(Val::Num));
        fire(env, self.frame, script, args);
    }

    pub(super) fn leave(&self, env: &WowLuaEnv) {
        fire(env, self.frame, "OnHyperlinkLeave", Vec::new());
    }
}

fn fire(env: &WowLuaEnv, id: u64, script: &str, args: Vec<Val>) {
    if let Err(error) = env.fire_script_handler(id, script, args) {
        eprintln!("SimpleHTML {id} {script} failed: {error}");
    }
}

/// Frame `id` with its screen rectangle, if it takes hyperlink input.
fn hyperlink_frame(state: &SimState, id: u64) -> Option<(&Frame, LayoutRect)> {
    let frame = state.widgets.get(id)?;
    let disabled = frame
        .simple_html
        .as_ref()
        .is_some_and(|data| !data.hyperlinks_enabled);
    if frame.widget_type != WidgetType::SimpleHTML || disabled {
        return None;
    }
    let rect = wow_ui_sim::layout::apply_scroll_offsets(&state.widgets, id, frame.layout_rect?);
    Some((frame, rect))
}

/// The text systems that draw, which the hit test reads layouts from.
pub(super) struct TextLayouts<'a> {
    pub(super) fonts: &'a mut WowFontSystem,
    pub(super) atlas: &'a mut GlyphAtlas,
}

/// The hyperlink of frame `id` whose rectangle holds every one of `points`.
pub(super) fn find_link(
    state: &SimState,
    id: u64,
    mut layouts: TextLayouts<'_>,
    points: &[Point],
) -> Option<PointedLink> {
    let (frame, rect) = hyperlink_frame(state, id)?;
    let scale = frame.effective_scale.max(f32::EPSILON);
    let layout = layout_document(frame, rect.width / scale, layouts.fonts);
    let ui_scale = wow_ui_sim::render::texture::UI_SCALE;
    let screen = Rectangle::new(
        Point::new(rect.x * ui_scale, rect.y * ui_scale),
        Size::new(rect.width * ui_scale, rect.height * ui_scale),
    );
    let pointer = (points, scale * ui_scale);
    let mut blocks = layout.blocks.iter().enumerate();
    blocks.find_map(|(index, block)| {
        let place = BlockPlace {
            index,
            top: block.y,
            height: block.height,
        };
        let bounds = block_bounds(screen, block, pointer.1);
        link_in_block(&mut layouts, block, (id, place, bounds), pointer)
    })
}

/// The link of the block at `place` of frame `id`, drawn at `bounds`, that
/// holds the pointer.
fn link_in_block(
    layouts: &mut TextLayouts<'_>,
    block: &LaidOutBlock,
    (id, place, bounds): (u64, BlockPlace, Rectangle),
    (points, scale): (&[Point], f32),
) -> Option<PointedLink> {
    if !points.iter().all(|point| bounds.contains(*point)) {
        return None;
    }
    let rects = block_link_rects(layouts.fonts, layouts.atlas, block, bounds, scale);
    let hit = rects
        .into_iter()
        .find(|found| points.iter().all(|point| found.rect.contains(*point)))?;
    let link = &block.block.links[hit.span];
    let local = [
        hit.rect.x - bounds.x,
        bounds.y - hit.rect.y,
        hit.rect.width,
        hit.rect.height,
    ];
    Some(PointedLink {
        frame: id,
        target: link.target.clone(),
        text: link.text.clone(),
        block: place,
        rect: local.map(|value| f64::from(value / scale)),
    })
}

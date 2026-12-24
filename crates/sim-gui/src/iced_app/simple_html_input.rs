//! Resolve the pointer against the same shaped document used for emission, and
//! run the hyperlink scripts with the result.
use iced::Point;
use rilua::Val;
use wow_ui_sim::LayoutRect;
use wow_ui_sim::lua_api::simple_html::layout::{LaidOutBlock, layout_document};
use wow_ui_sim::lua_api::simple_html::region::{BlockPlace, block_region};
use wow_ui_sim::lua_api::{SimState, WowLuaEnv};
use wow_ui_sim::render::WowFontSystem;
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

/// The hyperlink of frame `id` whose rectangle holds every one of `points`.
pub(super) fn find_link(
    state: &SimState,
    id: u64,
    fonts: &mut WowFontSystem,
    points: &[Point],
) -> Option<PointedLink> {
    let (frame, rect) = hyperlink_frame(state, id)?;
    let scale = frame.effective_scale.max(f32::EPSILON);
    let layout = layout_document(frame, rect.width / scale, fonts);
    let link = layout.links.into_iter().find(|link| {
        points.iter().all(|point| {
            let local = local_point(*point, rect, scale);
            link.contains(local.x, local.y)
        })
    })?;
    let block = block_place(&layout.blocks, link.y)?;
    Some(PointedLink {
        frame: id,
        target: link.target,
        text: link.text,
        block,
        rect: [link.x, block.top - link.y, link.width, link.height].map(f64::from),
    })
}

/// The block that holds the document height `y`.
fn block_place(blocks: &[LaidOutBlock], y: f32) -> Option<BlockPlace> {
    let index = blocks.iter().rposition(|block| block.y <= y)?;
    Some(BlockPlace {
        index,
        top: blocks[index].y,
        height: blocks[index].height,
    })
}

fn local_point(point: Point, rect: LayoutRect, scale: f32) -> Point {
    let ui_scale = wow_ui_sim::render::texture::UI_SCALE;
    Point::new(
        (point.x / ui_scale - rect.x) / scale,
        (point.y / ui_scale - rect.y) / scale,
    )
}

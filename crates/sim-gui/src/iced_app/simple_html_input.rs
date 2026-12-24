//! Resolve the pointer against the same shaped document used for emission, and
//! run the hyperlink scripts with the result.
use iced::Point;
use rilua::Val;
use wow_ui_sim::LayoutRect;
use wow_ui_sim::lua_api::simple_html::layout::layout_document;
use wow_ui_sim::lua_api::{SimState, WowLuaEnv};
use wow_ui_sim::render::WowFontSystem;
use wow_ui_sim::widget::{Frame, WidgetType};

/// A hyperlink under the pointer.
#[derive(Clone, PartialEq)]
pub(crate) struct PointedLink {
    frame: u64,
    target: String,
    text: String,
    /// Left, top, width and height of the hit rectangle in the frame's UI
    /// coordinates. INFERRED: the origin is the bottom left of the screen, as
    /// for `GetLeft` and `GetTop`.
    rect: [f64; 4],
}

impl PointedLink {
    /// Run `script` with the native arguments: link, text, `button` for a
    /// click, region and rectangle. The simulator has no FontString for a
    /// SimpleHTML block, so the region is nil.
    pub(super) fn fire(&self, env: &WowLuaEnv, script: &str, button: Option<&str>) {
        let mut args = vec![env.lua_string(&self.target), env.lua_string(&self.text)];
        args.extend(button.map(|button| env.lua_string(button)));
        args.push(Val::Nil);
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
    let link = layout_document(frame, rect.width / scale, fonts)
        .links
        .into_iter()
        .find(|link| {
            points.iter().all(|point| {
                let local = local_point(*point, rect, scale);
                link.contains(local.x, local.y)
            })
        })?;
    let left = rect.x / scale + link.x;
    let top = (state.screen_height - rect.y) / scale - link.y;
    Some(PointedLink {
        frame: id,
        target: link.target,
        text: link.text,
        rect: [left, top, link.width, link.height].map(f64::from),
    })
}

fn local_point(point: Point, rect: LayoutRect, scale: f32) -> Point {
    let ui_scale = wow_ui_sim::render::texture::UI_SCALE;
    Point::new(
        (point.x / ui_scale - rect.x) / scale,
        (point.y / ui_scale - rect.y) / scale,
    )
}

use crate::widget::TextJustify;
pub(crate) use sim_base::render::indented_wrap::SIZE_TOLERANCE;
pub use sim_base::render::indented_wrap::Wrap;
pub(crate) use sim_base::render::indented_wrap::line_room;
pub use sim_base::render::indented_wrap::wrap_limit;

/// Where a line of `line_width` starts in bounds `width` wide: the point of the
/// bounds its text is justified to, from their left, and the offset of the line
/// from that point. `indent` is zero for the first line.
pub fn line_x(justify: TextJustify, width: f32, line_width: f32, indent: f32) -> (f32, f32) {
    match justify {
        TextJustify::Left => (0.0, indent),
        TextJustify::Center => (width / 2.0, -line_width / 2.0),
        TextJustify::Right => (width, -line_width - indent),
    }
}

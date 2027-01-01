pub use sim_base::layout::anchor_position;
pub use sim_base::layout::apply_scroll_offsets;
pub use sim_base::layout::compute_frame_rect;
pub use sim_base::layout::compute_frame_rect_cached;
pub use sim_base::layout::frame_position_from_anchor;
pub use sim_frames::layout::ScrollOffsetCache;
#[path = "layout_cache.rs"]
mod layout_cache;
pub use layout_cache::{CachedFrameLayout, LayoutCache};

#[path = "layout_line.rs"]
mod layout_line;
#[path = "layout_render_eligibility.rs"]
mod layout_render_eligibility;
#[path = "layout_slider_thumb.rs"]
mod layout_slider_thumb;
pub use layout_line::{line_anchor_targets, line_endpoint};
pub use layout_render_eligibility::frame_has_layout_anchor;
pub use layout_slider_thumb::resolved_slider_thumb_rect;

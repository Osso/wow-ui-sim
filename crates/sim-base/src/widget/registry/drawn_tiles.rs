//! Textures whose repeated picture must be measured again. The layout and the tile setters only
//! mark; the frame update of a visible texture stores the size (clean-room answer 692, F).

use super::WidgetRegistry;
use super::size_changes::resolved_frame_size;

impl WidgetRegistry {
    pub fn mark_tiles(&mut self, id: u64) {
        self.marked_tiles.insert(id);
    }

    /// The marked textures that are visible, in id order. A hidden texture keeps its mark.
    pub fn visible_marked_tiles(&mut self) -> Vec<u64> {
        let mut marked = std::mem::take(&mut self.marked_tiles);
        marked.retain(|id| self.get(*id).is_some());
        let visible = marked.iter().copied();
        let mut visible: Vec<u64> = visible.filter(|id| self.is_ancestor_visible(*id)).collect();
        visible.sort_unstable();
        self.marked_tiles = marked;
        visible
    }

    /// Store the drawn size of each axis that repeats, and remove the mark. An axis without a
    /// size keeps its value.
    pub fn draw_tiles(&mut self, id: u64) {
        self.marked_tiles.remove(&id);
        let Some(frame) = self.widgets.get_mut(&id) else {
            return;
        };
        let (width, height) = resolved_frame_size(frame, &self.layout_pixel_scale);
        let axes = [(frame.horiz_tile, width), (frame.vert_tile, height)];
        for (drawn, (repeats, size)) in frame.drawn_tiles.iter_mut().zip(axes) {
            if repeats && size > 0.0 {
                *drawn = Some(size);
            }
        }
    }
}

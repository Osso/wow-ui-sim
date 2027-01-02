//! Render groups: subtrees that draw as one block (clean-room answer 208).
//! The draw order and the dirty strata mask use these rules.

use super::WidgetRegistry;
use crate::widget::{DrawLayer, Frame, FrameStrata, WidgetType};

/// A part of a Cooldown that a region draws at its own key (clean-room answer
/// 209, section 1). The Cooldown itself draws the swipe and the bling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CooldownPart {
    Edge,
    Countdown,
}

pub(crate) fn is_region(widget_type: WidgetType) -> bool {
    matches!(
        widget_type,
        WidgetType::Texture | WidgetType::FontString | WidgetType::Line
    )
}

/// UIParent and WorldFrame: their children are roots of the strata.
pub(crate) fn is_strata_root_boundary(frame: &Frame) -> bool {
    matches!(frame.name.as_deref(), Some("UIParent" | "WorldFrame"))
}

/// UIParent and WorldFrame are never groups (simulator choice).
pub(crate) fn starts_render_group(frame: &Frame, parent: Option<&Frame>) -> bool {
    !is_strata_root_boundary(frame)
        && (frame.toplevel
            || frame.flattens_render_layers
            || frame.is_frame_buffer
            || frame.clips_children
            || parent.is_some_and(|parent| parent.scroll_child_id == Some(frame.id)))
}

impl WidgetRegistry {
    /// The Cooldown that `region` draws a part of.
    pub fn cooldown_part(&self, region: &Frame) -> Option<(&Frame, CooldownPart)> {
        let cooldown = self.get(region.parent_id?)?;
        let part = if cooldown.cooldown_edge_region_id == Some(region.id) {
            CooldownPart::Edge
        } else if cooldown.cooldown_countdown_font_string_id == Some(region.id) {
            CooldownPart::Countdown
        } else {
            return None;
        };
        Some((cooldown, part))
    }

    /// The MessageFrame and the message of a line in another draw layer than the one of a new line.
    /// Such a line is drawn in the turn of its FontString, and the other ones with their frame.
    pub fn moved_message_line(&self, region: &Frame) -> Option<(&Frame, i64)> {
        let message = region.message_line_id?;
        let moved = region.draw_layer != DrawLayer::Artwork;
        Some((self.get(region.parent_id.filter(|_| moved)?)?, message))
    }

    /// The strata whose bucket draws a frame or region: that of its outermost
    /// render group. Without a group: of the frame, or of a region's parent.
    pub(crate) fn draw_strata(&self, id: u64) -> Option<FrameStrata> {
        let item = self.get(id)?;
        let parent = item.parent_id.and_then(|parent| self.get(parent));
        let owner = parent.filter(|_| is_region(item.widget_type));
        let mut current = Some(owner.unwrap_or(item));
        let mut strata = current?.frame_strata;
        while let Some(frame) = current {
            current = frame.parent_id.and_then(|parent| self.get(parent));
            if starts_render_group(frame, current) {
                strata = frame.frame_strata;
            }
        }
        Some(strata)
    }

    /// The strata bits that draw `root_id` and its subtree now.
    pub fn drawn_strata_mask(&self, root_id: u64) -> u16 {
        let mut mask = 0;
        let mut queue = vec![root_id];
        while let Some(id) = queue.pop() {
            mask |= self.strata_bit_for(id);
            if let Some(frame) = self.get(id) {
                queue.extend_from_slice(&frame.children);
            }
        }
        mask
    }

    /// Dirty strata that a write took frames from. `mask` is their
    /// `drawn_strata_mask` from before it: the drain reads only the new strata.
    pub fn mark_strata_dirty(&self, mask: u16) {
        self.render_dirty_strata
            .set(self.render_dirty_strata.get() | mask);
    }
}

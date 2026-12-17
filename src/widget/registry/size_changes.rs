//! Resolved frame sizes and the OnSizeChanged change set fed by layout resolution.

use super::{WidgetRegistry, pixel_scale::LayoutPixelScale};
use crate::layout::CachedFrameLayout;
use crate::widget::{Frame, WidgetType};

/// Size deltas below this are float noise from rect/scale division, not resizes.
const SIZE_EPSILON: f32 = 1e-3;

/// Whether `GetSize` reads the resolved layout rect instead of the explicit size.
pub(crate) fn has_queryable_rect(frame: &Frame, id: u64) -> bool {
    id == 1 || !frame.anchors.is_empty() || frame.name.as_deref() == Some("UIParent")
}

impl WidgetRegistry {
    /// The explicit frame-unit size used when no valid rect is available.
    pub(crate) fn stored_size(&self, id: u64) -> (f32, f32) {
        let Some(frame) = self.get(id) else {
            return (0.0, 0.0);
        };
        stored_frame_size(frame, &self.layout_pixel_scale)
    }

    pub(crate) fn queue_child_layout(&mut self, id: u64) {
        if let Some(frame) = self.widgets.get(&id) {
            self.rect_dirty_ids.extend(frame.children.iter().copied());
        }
    }

    pub(crate) fn queue_geometry_change(&mut self, id: u64) {
        self.invalidate_rect_chain(id);
        self.mark_rect_dirty(id);
    }

    /// Take rect-dirty roots that are effectively visible or anchor a visible
    /// frame. Hidden roots stay dirty until shown or resolved by a getter.
    pub(crate) fn take_visible_rect_dirty(&mut self) -> rustc_hash::FxHashSet<u64> {
        let dirty = std::mem::take(&mut self.rect_dirty_ids);
        let mut visible = rustc_hash::FxHashSet::default();
        for id in dirty {
            if self.layout_root_has_visible_frame(id) {
                visible.insert(id);
            } else {
                self.rect_dirty_ids.insert(id);
            }
        }
        visible
    }

    fn layout_root_has_visible_frame(&self, root: u64) -> bool {
        let mut pending = vec![root];
        let mut visited = rustc_hash::FxHashSet::default();
        while let Some(id) = pending.pop() {
            if !visited.insert(id) {
                continue;
            }
            if self.is_ancestor_visible(id) {
                return true;
            }
            if let Some(dependents) = self.get_anchor_dependents(id) {
                pending.extend(dependents.iter().copied());
            }
        }
        false
    }

    /// W1 (cleanroom-answer-1): size/scale invalidation runs synchronously over
    /// the frame and its children on Retail, PTR and Forever. Only Retail also
    /// walks frames anchored to this frame; Forever and PTR size/scale bodies
    /// do not. Queueing remains separate: only the initiating frame is a layout
    /// root.
    pub(crate) fn invalidate_rect_chain(&mut self, id: u64) {
        let profile = crate::client_profile::ACTIVE;
        if !profile.shares_retail_12_api() {
            return;
        }
        let walk_dependents = profile == crate::client_profile::ClientProfile::Retail;
        let mut pending = vec![id];
        while let Some(id) = pending.pop() {
            let Some(frame) = self.widgets.get_mut(&id) else {
                continue;
            };
            if frame.rect_needs_resolution {
                continue;
            }
            frame.rect_needs_resolution = true;
            frame.rect_valid = false;
            pending.extend_from_slice(&frame.children);
            if walk_dependents && let Some(dependents) = self.get_anchor_dependents(id) {
                pending.extend(dependents.iter().copied());
            }
        }
    }

    /// Write resolved geometry and schedule size notifications with one frame lookup.
    pub(crate) fn store_resolved_layout(
        &mut self,
        id: u64,
        layout: CachedFrameLayout,
    ) -> Option<&[u64]> {
        if !self.pending_layout_ids.is_empty() {
            self.pending_layout_ids.remove(&id);
        }
        let frame = self.widgets.get_mut(&id)?;
        frame.layout_rect = Some(layout.rect);
        frame.rect_valid = layout.rect_valid;
        frame.rect_needs_resolution = false;
        frame.anchor_invalidated = layout.anchor_invalidated;
        if update_reported_size(frame, &self.layout_pixel_scale) {
            self.size_changed_ids.insert(id);
        }
        Some(&frame.children)
    }

    /// Take queued size changes in id order, with the size each reports.
    pub(crate) fn drain_size_changes(&mut self) -> Vec<(u64, (f32, f32))> {
        if self.size_changed_ids.is_empty() {
            return Vec::new();
        }
        let mut ids: Vec<u64> = self.size_changed_ids.drain().collect();
        ids.sort_unstable();
        ids.into_iter()
            .filter_map(|id| self.get(id).map(|frame| (id, frame.reported_size)))
            .collect()
    }
}

fn stored_frame_size(frame: &Frame, scale: &LayoutPixelScale) -> (f32, f32) {
    (
        scale.round_value(frame, frame.width, true),
        scale.round_value(frame, frame.height, true),
    )
}

/// The frame-unit size `GetSize` reports from the frame's current layout state.
fn resolved_frame_size(frame: &Frame, scale: &LayoutPixelScale) -> (f32, f32) {
    // FontString:GetWidth reports its text extent even when anchors determine the rect.
    if frame.widget_type == WidgetType::FontString && frame.width > 0.0 {
        return stored_frame_size(frame, scale);
    }
    if has_queryable_rect(frame, frame.id)
        && let Some(rect) = frame.layout_rect
    {
        let eff_scale = frame.effective_scale.max(1e-6);
        return (rect.width / eff_scale, rect.height / eff_scale);
    }
    stored_frame_size(frame, scale)
}

fn update_reported_size(frame: &mut Frame, scale: &LayoutPixelScale) -> bool {
    if !supports_scripts(frame.widget_type) {
        return false;
    }
    let size = resolved_frame_size(frame, scale);
    let (old_width, old_height) = frame.reported_size;
    if (size.0 - old_width).abs() <= SIZE_EPSILON && (size.1 - old_height).abs() <= SIZE_EPSILON {
        return false;
    }
    frame.reported_size = size;
    true
}

/// Regions (textures, font strings, lines) carry no script handlers.
fn supports_scripts(widget_type: WidgetType) -> bool {
    !matches!(
        widget_type,
        WidgetType::FontString | WidgetType::Texture | WidgetType::Line
    )
}

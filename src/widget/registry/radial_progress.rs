//! Radial progress of textures: which part of a full turn around its center a texture draws.

use super::WidgetRegistry;
use rustc_hash::{FxHashMap, FxHashSet};

/// The values of the `RadialProgressBar` methods of a texture. All but `reverse` are 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RadialProgress {
    pub percent: f64,
    pub start_offset: f64,
    /// The part of the bar that is cut away.
    pub end_offset: f64,
    /// Known gap: the soft edge is not drawn.
    pub feather: f64,
    pub reverse: bool,
}

impl Default for RadialProgress {
    fn default() -> Self {
        Self {
            percent: 1.0,
            start_offset: 0.0,
            end_offset: 0.0,
            feather: 0.0,
            reverse: false,
        }
    }
}

/// Empty for most screens, so that drawing costs one check per region.
#[derive(Debug, Default)]
pub(super) struct RadialProgressBars {
    textures: FxHashMap<u64, RadialProgress>,
    /// Status bars in `Enum.StatusBarRenderMode.Radial`.
    status_bars: FxHashSet<u64>,
}

impl WidgetRegistry {
    /// The radial progress of a texture, or None for a texture that draws whole.
    pub fn radial_progress(&self, id: u64) -> Option<RadialProgress> {
        self.radial_progress_bars.textures.get(&id).copied()
    }

    /// Change the radial progress. Each setter turns the radial drawing on.
    pub(crate) fn change_radial_progress(
        &mut self,
        id: u64,
        change: impl FnOnce(&mut RadialProgress),
    ) {
        let previous = self.radial_progress(id);
        let mut next = previous.unwrap_or_default();
        change(&mut next);
        if previous != Some(next) {
            self.radial_progress_bars.textures.insert(id, next);
            self.mark_visual_dirty(id);
        }
    }

    #[cfg(feature = "retail-12-1-0")]
    pub(crate) fn clear_radial_progress(&mut self, id: u64) {
        if self.radial_progress_bars.textures.remove(&id).is_some() {
            self.mark_visual_dirty(id);
        }
    }

    pub(crate) fn is_radial_statusbar(&self, id: u64) -> bool {
        self.radial_progress_bars.status_bars.contains(&id)
    }

    /// Set the render mode of a status bar and tell whether it changed.
    #[cfg(feature = "retail-12-1-0")]
    pub(crate) fn set_radial_statusbar(&mut self, id: u64, radial: bool) -> bool {
        if radial {
            self.radial_progress_bars.status_bars.insert(id)
        } else {
            self.radial_progress_bars.status_bars.remove(&id)
        }
    }
}

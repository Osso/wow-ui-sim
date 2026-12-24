//! Draw order of the listed ids: one sort key per id (clean-room answers 204 B
//! and 208).
//!
//! The key is the group entry of each enclosing render group, outermost first,
//! then the entry of the id. The first entry names the strata of the bucket.

use rustc_hash::FxHashMap;

use crate::widget::{
    DrawLayer, Frame, FrameStrata, WidgetRegistry, WidgetType, is_region, starts_render_group,
};

/// Below every frame slot and region of the same strata, raised value and level.
const GROUP_LAYER: u8 = 0;
/// The slot of a frame that draws only a fill or a backdrop.
const FILL_LAYER: u8 = 1;
/// Sublevels count twice, so that the swipe has a place between two of them.
const fn sublevel_rank(sublevel: i32) -> i32 {
    2 * sublevel
}

/// Font strings and text slots are above each texture sublevel of their layer.
const TEXT_SUBLEVEL: i32 = sublevel_rank(8);
/// A Cooldown draws swipe and bling with the key of an ARTWORK 0 texture
/// (clean-room answer 209). Native order in that tie is unknown; the swipe is
/// above the icon, as the player sees it (SIM).
const SWIPE_RANK: (u8, i32) = (region_layer(DrawLayer::Artwork), sublevel_rank(0) + 1);

const fn region_layer(layer: DrawLayer) -> u8 {
    layer as u8 + FILL_LAYER
}

/// Fields are in comparison order. Region order and id break full ties (SIM).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Entry {
    strata: usize,
    raised: u64,
    level: i32,
    layer: u8,
    sublevel: i32,
    region_order: u64,
    id: u64,
}

/// `owner` gives strata, raised value and level: the parent for a region.
fn entry(owner: &Frame, item: &Frame, (layer, sublevel): (u8, i32)) -> Entry {
    Entry {
        strata: owner.frame_strata.as_index(),
        raised: owner.raised,
        level: owner.frame_level,
        layer,
        sublevel,
        region_order: item.region_order,
        id: item.id,
    }
}

fn region_rank(region: &Frame) -> (u8, i32) {
    let sublevel = match region.widget_type {
        WidgetType::FontString => TEXT_SUBLEVEL,
        _ => sublevel_rank(region.draw_sub_layer),
    };
    (region_layer(region.draw_layer), sublevel)
}

fn slot_rank(frame: &Frame) -> (u8, i32) {
    match frame.widget_type {
        WidgetType::CheckButton
        | WidgetType::EditBox
        | WidgetType::GameTooltip
        | WidgetType::MessageFrame
        | WidgetType::SimpleHTML => (region_layer(DrawLayer::Artwork), TEXT_SUBLEVEL),
        WidgetType::Cooldown => SWIPE_RANK,
        _ => (FILL_LAYER, 0),
    }
}

type DrawKey = Vec<Entry>;

struct DrawKeys<'a> {
    widgets: &'a WidgetRegistry,
    /// Group entries of a frame and of its ancestors, outermost first.
    group_paths: FxHashMap<u64, DrawKey>,
}

impl<'a> DrawKeys<'a> {
    fn new(widgets: &'a WidgetRegistry) -> Self {
        Self {
            widgets,
            group_paths: FxHashMap::default(),
        }
    }

    fn key(&mut self, id: u64) -> Option<DrawKey> {
        let widgets = self.widgets;
        let item = widgets.get(id)?;
        let region = is_region(item.widget_type);
        let parent = item.parent_id.and_then(|parent| widgets.get(parent));
        let owner = parent.filter(|_| region).unwrap_or(item);
        let rank = if region {
            region_rank(item)
        } else {
            slot_rank(item)
        };
        let mut key = self.group_path(owner);
        key.push(entry(owner, item, rank));
        Some(key)
    }

    fn group_path(&mut self, frame: &Frame) -> DrawKey {
        if let Some(path) = self.group_paths.get(&frame.id) {
            return path.clone();
        }
        let widgets = self.widgets;
        let parent = frame.parent_id.and_then(|id| widgets.get(id));
        let mut path = parent.map_or_else(Vec::new, |parent| self.group_path(parent));
        if starts_render_group(frame, parent) {
            path.push(entry(frame, frame, (GROUP_LAYER, 0)));
        }
        self.group_paths.insert(frame.id, path.clone());
        path
    }

    fn sorted(&mut self, ids: Vec<u64>) -> Vec<(DrawKey, u64)> {
        let mut keyed: Vec<_> = ids
            .into_iter()
            .filter_map(|id| Some((self.key(id)?, id)))
            .collect();
        keyed.sort_unstable();
        keyed
    }
}

/// Sort the listed ids into one bucket per strata.
pub(super) fn build_buckets(widgets: &WidgetRegistry, listed: Vec<u64>) -> Vec<Vec<u64>> {
    let mut buckets = vec![Vec::new(); FrameStrata::COUNT];
    for (key, id) in DrawKeys::new(widgets).sorted(listed) {
        buckets[key[0].strata].push(id);
    }
    buckets
}

/// Put ids that are not in `buckets` at their places. Show and hide change the
/// list, not the keys of the ids that stay.
pub(super) fn merge_into_buckets(
    widgets: &WidgetRegistry,
    buckets: &mut [Vec<u64>],
    added: Vec<u64>,
) {
    let mut keys = DrawKeys::new(widgets);
    let added = keys.sorted(added);
    for (strata, bucket) in buckets.iter_mut().enumerate() {
        let mut merged = Vec::new();
        let mut taken = 0;
        for (key, id) in added.iter().filter(|(key, _)| key[0].strata == strata) {
            taken += bucket[taken..]
                .partition_point(|&other| keys.key(other).is_some_and(|other| other < *key));
            merged.push((taken, *id));
        }
        splice_at(bucket, merged);
    }
}

/// Insert each id before the position it names. Positions do not decrease.
fn splice_at(bucket: &mut Vec<u64>, insertions: Vec<(usize, u64)>) {
    if insertions.is_empty() {
        return;
    }
    let mut spliced = Vec::with_capacity(bucket.len() + insertions.len());
    let mut copied = 0;
    for (position, id) in insertions {
        spliced.extend_from_slice(&bucket[copied..position]);
        spliced.push(id);
        copied = position;
    }
    spliced.extend_from_slice(&bucket[copied..]);
    *bucket = spliced;
}

#[cfg(test)]
#[path = "state_render_order_tests.rs"]
mod tests;

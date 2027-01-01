//! Draw and mouse order of the listed ids: one sort key per id and order
//! (clean-room answers 204 B and 208).
//!
//! The key is the group entry of each enclosing render group, outermost first,
//! then the entry of the id. The first entry names the strata of the bucket.

use std::cmp::Ordering;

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

/// Font strings and text slots are above each texture sublevel of their layer
/// (clean-room answers 209 and 261: VERIFIED on Retail and Mists).
const TEXT_SUBLEVEL: i32 = sublevel_rank(8);
/// A Cooldown draws swipe and bling with the key of an ARTWORK 0 texture
/// (clean-room answer 209). Native order in that tie is unknown; the swipe is
/// above the icon, as the player sees it (SIM).
const SWIPE_RANK: (u8, i32) = (region_layer(DrawLayer::Artwork), sublevel_rank(0) + 1);

const fn region_layer(layer: DrawLayer) -> u8 {
    layer as u8 + FILL_LAYER
}

/// Both orders compare strata, raised value and level. Draw then compares layer,
/// sublevel, mask count, the order of the frames and the draw list of the frame. Mouse knows no layers: the
/// deeper frame is on top
/// (SIM), then the frame that entered the mouse list first.
#[derive(Clone, Copy)]
pub(super) enum Order {
    Draw,
    Mouse,
}

impl Order {
    /// The mouse list leaves out a region that takes no input. `change_hit_grid_input`
    /// refreshes the lists when a region starts to take input.
    fn lists(self, item: &Frame) -> bool {
        match self {
            Order::Draw => true,
            Order::Mouse => !is_region(item.widget_type) || item.has_hit_grid_input(),
        }
    }
}

/// `rank` decides first. Then draw compares the frames (`DrawKeys::compare`), and `tie`
/// and id compare the items of one frame.
#[derive(Clone, Copy)]
struct Entry {
    rank: Rank,
    /// Draw: the frame of the item. Mouse: 0, so that the frames do not decide.
    frame: u64,
    /// Draw: the place of that frame in the list of a strata. Mouse: 0.
    frame_place: u64,
    tie: u64,
    id: u64,
}

/// Fields are in comparison order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Rank {
    strata: usize,
    raised: u64,
    level: i32,
    /// Draw: the layer. Mouse: the number of ancestors.
    layer: u32,
    sublevel: i32,
    /// Draw: the number of mask textures. Mouse: 0.
    masks: usize,
}

/// Where an item stands within its owner.
struct Place {
    rank: (u8, i32),
    /// Draw: the place among items of the same rank.
    list: u64,
    /// Mouse: the number of ancestors.
    depth: u32,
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
    order: Order,
    group_paths: FxHashMap<u64, GroupPath>,
}

/// What a frame gives to the keys of its regions.
#[derive(Clone, Default)]
struct GroupPath {
    /// Group entries of the frame and of its ancestors, outermost first.
    entries: DrawKey,
    /// Number of the ancestors.
    depth: u32,
}

/// Place of a region in the draw list of `owner`. When the owner becomes visible it builds
/// the list in attach order, a later show of the region puts it at the end. A region without
/// a parent is its own owner; its show is not that of a frame.
fn region_draw_place(region: &Frame, owner: &Frame) -> u64 {
    if region.show_order > owner.show_order || region.id == owner.id && region.show_order > 0 {
        region.show_order
    } else {
        region.region_order
    }
}

/// Place in the list of a strata: the frame that became visible last is the first. Regions
/// without a parent are after all frames and compare by their own places (SIM).
fn strata_list_place(owner: &Frame) -> u64 {
    if is_region(owner.widget_type) {
        u64::MAX
    } else {
        u64::MAX - owner.show_order
    }
}

/// Order of a walk of the tree: a frame before its descendants, children in child-list order.
fn compare_in_tree<'a>(widgets: &'a WidgetRegistry, a: &'a Frame, b: &'a Frame) -> Ordering {
    let parent = |frame: &Frame| frame.parent_id.and_then(|id| widgets.get(id));
    let depth = |frame| std::iter::successors(parent(frame), |&above| parent(above)).count();
    let (depth_a, depth_b) = (depth(a), depth(b));
    let (mut a, mut b) = (a, b);
    for _ in depth_b..depth_a {
        a = parent(a).unwrap_or(a);
    }
    for _ in depth_a..depth_b {
        b = parent(b).unwrap_or(b);
    }
    if a.id == b.id {
        return depth_a.cmp(&depth_b);
    }
    while a.parent_id != b.parent_id {
        let (Some(above_a), Some(above_b)) = (parent(a), parent(b)) else {
            break;
        };
        (a, b) = (above_a, above_b);
    }
    a.region_order.cmp(&b.region_order)
}

impl<'a> DrawKeys<'a> {
    fn new(widgets: &'a WidgetRegistry, order: Order) -> Self {
        Self {
            widgets,
            order,
            group_paths: FxHashMap::default(),
        }
    }

    /// `owner` gives strata, raised value and level: the parent for a region.
    fn entry(&self, owner: &Frame, item: &Frame, place: Place) -> Entry {
        let (layer, sublevel, masks, frame, frame_place, tie) = match self.order {
            Order::Draw => {
                let (layer, sublevel) = place.rank;
                let masks = item.mask_textures.len();
                (
                    u32::from(layer),
                    sublevel,
                    masks,
                    owner.id,
                    strata_list_place(owner),
                    place.list,
                )
            }
            Order::Mouse => (place.depth, 0, 0, 0, 0, u64::MAX - item.mouse_entry),
        };
        Entry {
            rank: Rank {
                strata: owner.frame_strata.as_index(),
                raised: owner.raised,
                level: owner.frame_level,
                layer,
                sublevel,
                masks,
            },
            frame,
            frame_place,
            tie,
            id: item.id,
        }
    }

    fn key(&mut self, id: u64) -> Option<DrawKey> {
        let widgets = self.widgets;
        let item = widgets.get(id)?;
        let region = is_region(item.widget_type);
        let parent = item.parent_id.and_then(|parent| widgets.get(parent));
        let owner = parent.filter(|_| region).unwrap_or(item);
        let path = self.group_path(owner);
        let (rank, list) = if region {
            (region_rank(item), region_draw_place(item, owner))
        } else {
            (slot_rank(item), 0)
        };
        let depth = path.depth + u32::from(owner.id != item.id);
        let mut key = path.entries;
        key.push(self.entry(owner, item, Place { rank, list, depth }));
        Some(key)
    }

    /// Walk up to the nearest frame with a known path, then down. A recursion
    /// would overflow the stack on a very deep parent chain.
    fn group_path(&mut self, frame: &'a Frame) -> GroupPath {
        let widgets = self.widgets;
        let mut unknown = Vec::new();
        let mut current = Some(frame);
        let mut known = None;
        while let Some(frame) = current {
            known = self.group_paths.get(&frame.id).cloned();
            if known.is_some() {
                break;
            }
            unknown.push(frame);
            current = frame.parent_id.and_then(|id| widgets.get(id));
        }
        for frame in unknown.into_iter().rev() {
            known = Some(self.extend_group_path(frame, known));
        }
        known.unwrap_or_default()
    }

    /// The path of `frame` from that of its parent, `None` for a root.
    fn extend_group_path(&mut self, frame: &Frame, above: Option<GroupPath>) -> GroupPath {
        let parent = frame.parent_id.and_then(|id| self.widgets.get(id));
        let mut path = above.map_or_else(GroupPath::default, |above| GroupPath {
            depth: above.depth + 1,
            ..above
        });
        if starts_render_group(frame, parent) {
            let place = Place {
                rank: (GROUP_LAYER, 0),
                list: 0,
                depth: path.depth,
            };
            path.entries.push(self.entry(frame, frame, place));
        }
        self.group_paths.insert(frame.id, path.clone());
        path
    }

    /// Compare two keys, bottom first. The first entry is in the list of a strata, the
    /// next ones are in a render group.
    fn compare(&self, a: &DrawKey, b: &DrawKey) -> Ordering {
        for (place, (a, b)) in a.iter().zip(b).enumerate() {
            let order = a
                .rank
                .cmp(&b.rank)
                .then_with(|| match place {
                    0 => a.frame_place.cmp(&b.frame_place),
                    _ => self.compare_in_group(a.frame, b.frame),
                })
                .then_with(|| (a.tie, a.id).cmp(&(b.tie, b.id)));
            if order.is_ne() {
                return order;
            }
        }
        a.len().cmp(&b.len())
    }

    /// Order of two frames of a render group whose items have one rank (clean-room answer 488).
    fn compare_in_group(&self, a: u64, b: u64) -> Ordering {
        if a == b {
            return Ordering::Equal;
        }
        let (Some(a), Some(b)) = (self.widgets.get(a), self.widgets.get(b)) else {
            return Ordering::Equal;
        };
        compare_in_tree(self.widgets, a, b)
    }

    fn sorted(&mut self, ids: Vec<u64>) -> Vec<(DrawKey, u64)> {
        let (widgets, order) = (self.widgets, self.order);
        let mut keyed: Vec<_> = ids
            .into_iter()
            .filter(|&id| widgets.get(id).is_some_and(|item| order.lists(item)))
            .filter_map(|id| Some((self.key(id)?, id)))
            .collect();
        keyed.sort_unstable_by(|(a, _), (b, _)| self.compare(a, b));
        keyed
    }
}

/// Sort the listed ids into one bucket per strata.
pub(super) fn build_buckets(
    widgets: &WidgetRegistry,
    listed: Vec<u64>,
    order: Order,
) -> Vec<Vec<u64>> {
    let mut buckets = vec![Vec::new(); FrameStrata::COUNT];
    for (key, id) in DrawKeys::new(widgets, order).sorted(listed) {
        buckets[key[0].rank.strata].push(id);
    }
    buckets
}

/// Put ids that are not in `buckets` at their places. Show and hide change the
/// list, not the keys of the ids that stay.
pub(super) fn merge_into_buckets(
    widgets: &WidgetRegistry,
    buckets: &mut [Vec<u64>],
    added: Vec<u64>,
    order: Order,
) {
    let mut keys = DrawKeys::new(widgets, order);
    let added = keys.sorted(added);
    for (strata, bucket) in buckets.iter_mut().enumerate() {
        let mut merged = Vec::new();
        let mut taken = 0;
        for (key, id) in added.iter().filter(|(key, _)| key[0].rank.strata == strata) {
            taken += bucket[taken..].partition_point(|&other| {
                let other = keys.key(other);
                other.is_some_and(|other| keys.compare(&other, key).is_lt())
            });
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

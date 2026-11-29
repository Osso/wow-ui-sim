//! Order ordinary region commands within shared groups without moving frame slots.

use rustc_hash::FxHashMap;

use super::state_render_buckets::{is_region, is_strata_root_boundary};
use crate::widget::{DrawLayer, Frame, WidgetRegistry, WidgetType};

#[derive(Clone, Copy)]
enum RegionScope {
    Shared(Option<u64>),
    SpecialEmitter,
}

type ScopeCache = FxHashMap<u64, RegionScope>;
type DrawKey = (usize, i32, DrawLayer, i32);

#[derive(Default)]
struct RegionSlots {
    positions: Vec<usize>,
    commands: Vec<(DrawKey, u64)>,
}

/// R14 Q1–Q5 / R88h78: ordinary regions in a shared render group sort by
/// owner strata/level, then layer and effective sublevel. Keep DFS frame
/// slots and the existing tie order (native equal-key order is not known).
pub(super) fn order_group_regions(tree: &[u64], widgets: &WidgetRegistry) -> Vec<u64> {
    let groups = collect_region_slots(tree, widgets);
    let mut ordered = tree.to_vec();
    for mut slots in groups.into_values() {
        slots.commands.sort_by_key(|&(key, _)| key);
        for (position, (_, id)) in slots.positions.into_iter().zip(slots.commands) {
            ordered[position] = id;
        }
    }
    ordered
}

fn collect_region_slots(
    tree: &[u64],
    widgets: &WidgetRegistry,
) -> FxHashMap<Option<u64>, RegionSlots> {
    let mut groups = FxHashMap::<Option<u64>, RegionSlots>::default();
    let mut scope_cache = ScopeCache::default();
    for (position, &id) in tree.iter().enumerate() {
        let Some(region) = widgets.get(id).filter(|f| is_region(f.widget_type)) else {
            continue;
        };
        let Some((group, key)) = region_group_order(region, widgets, &mut scope_cache) else {
            continue;
        };
        let slots = groups.entry(group).or_default();
        slots.positions.push(position);
        slots.commands.push((key, id));
    }
    groups
}

fn region_group_order(
    region: &Frame,
    widgets: &WidgetRegistry,
    cache: &mut ScopeCache,
) -> Option<(Option<u64>, DrawKey)> {
    let owner = widgets.get(region.parent_id?)?;
    if is_strata_root_boundary(owner) {
        return None;
    }
    let RegionScope::Shared(group) = resolve_scope(owner, widgets, cache) else {
        return None;
    };
    Some((group, draw_key(owner, region)))
}

fn resolve_scope(owner: &Frame, widgets: &WidgetRegistry, cache: &mut ScopeCache) -> RegionScope {
    if let Some(&scope) = cache.get(&owner.id) {
        return scope;
    }
    let parent = owner.parent_id.and_then(|id| widgets.get(id));
    let inherited = match parent {
        Some(frame) if !is_strata_root_boundary(frame) => resolve_scope(frame, widgets, cache),
        _ => RegionScope::Shared(None),
    };
    let scope = if matches!(inherited, RegionScope::SpecialEmitter) || is_special_emitter(owner) {
        RegionScope::SpecialEmitter
    } else if starts_render_group(owner, parent) {
        RegionScope::Shared(Some(owner.id))
    } else {
        inherited
    };
    cache.insert(owner.id, scope);
    scope
}

fn is_special_emitter(frame: &Frame) -> bool {
    // These widgets emit internal text/skin commands in one frame slot.
    // Preserve their existing DFS placement, including tooltip NineSlice.
    matches!(
        frame.widget_type,
        WidgetType::EditBox | WidgetType::GameTooltip
    )
}

fn starts_render_group(frame: &Frame, parent: Option<&Frame>) -> bool {
    frame.toplevel
        || frame.flattens_render_layers
        || frame.clips_children
        || parent.is_some_and(|parent| parent.scroll_child_id == Some(frame.id))
}

fn draw_key(owner: &Frame, region: &Frame) -> DrawKey {
    let sublevel = match region.widget_type {
        WidgetType::FontString => 8,
        _ => region.draw_sub_layer,
    };
    (
        owner.frame_strata.as_index(),
        owner.frame_level,
        region.draw_layer,
        sublevel,
    )
}

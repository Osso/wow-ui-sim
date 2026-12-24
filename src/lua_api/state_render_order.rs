//! Order region commands and nested scroll-child groups in their enclosing list.

use rustc_hash::FxHashMap;
use std::ops::Range;

use super::state_render_buckets::{is_region, is_strata_root_boundary};
use crate::widget::{DrawLayer, Frame, WidgetRegistry, WidgetType};

#[derive(Clone, Copy)]
enum RegionScope {
    Shared(Option<u64>),
    SpecialEmitter,
}

type ScopeCache = FxHashMap<u64, RegionScope>;
// Internal ordering classes, not native numeric draw-layer constants.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum CommandLayer {
    ScrollChild,
    Region(DrawLayer),
    ClippedGroup,
}

type DrawKey = (usize, i32, CommandLayer, i32);

#[derive(Default)]
struct RegionSlots {
    positions: Vec<Range<usize>>,
    commands: Vec<(DrawKey, Range<usize>)>,
}

/// R14 Q1–Q5 / R88h104: regions sort by owner strata/level, layer and
/// effective sublevel. A scroll child contributes a nested list keyed by
/// the child itself, with a layer sentinel below BACKGROUND. Keep that
/// list intact when comparing it with ordinary commands in its outer list.
/// Forever uses the same rule by inference from the matching native key.
pub(super) fn order_group_regions(tree: &[u64], widgets: &WidgetRegistry) -> Vec<u64> {
    order_region_list(tree, widgets, None)
}

fn order_region_list(
    tree: &[u64],
    widgets: &WidgetRegistry,
    enclosing_scroll_child: Option<u64>,
) -> Vec<u64> {
    let groups = collect_region_slots(tree, widgets, enclosing_scroll_child);
    let mut ordered = Vec::with_capacity(tree.len());
    let mut cursor = 0;
    for mut slots in groups {
        slots.commands.sort_by_key(|(key, _)| *key);
        for (position, (_, command)) in slots.positions.into_iter().zip(slots.commands) {
            ordered.extend_from_slice(&tree[cursor..position.start]);
            let ids = &tree[command];
            if ids.len() > 1 {
                ordered.extend(order_region_list(ids, widgets, Some(ids[0])));
            } else {
                ordered.extend_from_slice(ids);
            }
            cursor = position.end;
        }
    }
    ordered.extend_from_slice(&tree[cursor..]);
    ordered
}

fn collect_region_slots(
    tree: &[u64],
    widgets: &WidgetRegistry,
    enclosing_scroll_child: Option<u64>,
) -> Vec<RegionSlots> {
    let mut groups = Vec::<RegionSlots>::new();
    let mut scope_cache = ScopeCache::default();
    let mut previous_scope = None;
    let mut position = 0;
    while position < tree.len() {
        let (span, scope, key) = classify_command(
            tree,
            position,
            widgets,
            &mut scope_cache,
            enclosing_scroll_child,
        );
        if scope != previous_scope {
            previous_scope = scope;
            groups.push(RegionSlots::default());
        }
        position = span.end;
        if let (Some(_), Some(key)) = (scope, key) {
            let slots = groups.last_mut().expect("a shared scope has a segment");
            slots.positions.push(span.clone());
            slots.commands.push((key, span));
        }
    }
    groups
}

type CommandScope = Option<Option<u64>>;
type Command = (Range<usize>, CommandScope, Option<DrawKey>);

fn classify_command(
    tree: &[u64],
    position: usize,
    widgets: &WidgetRegistry,
    cache: &mut ScopeCache,
    enclosing_scroll_child: Option<u64>,
) -> Command {
    let span = position..position + 1;
    let Some(frame) = widgets.get(tree[position]) else {
        return (span, None, None);
    };
    let parent = frame.parent_id.and_then(|id| widgets.get(id));
    let is_region = is_region(frame.widget_type);
    if Some(frame.id) != enclosing_scroll_child
        && let Some(layer) = nested_group_layer(frame, parent)
    {
        let scope = parent.and_then(|owner| shared_scope(owner, widgets, cache));
        if scope.is_some() {
            let end = scroll_group_end(tree, position, widgets);
            let key = (frame.frame_strata.as_index(), frame.frame_level, layer, 0);
            return (position..end, scope, Some(key));
        }
    }
    let owner = if is_region { parent } else { Some(frame) };
    let scope = owner.and_then(|owner| shared_scope(owner, widgets, cache));
    let key = owner
        .filter(|_| is_region)
        .map(|owner| draw_key(owner, frame));
    (span, scope, key)
}

fn nested_group_layer(frame: &Frame, parent: Option<&Frame>) -> Option<CommandLayer> {
    if is_scroll_child(frame, parent) {
        Some(CommandLayer::ScrollChild)
    } else if frame.clips_children && !is_special_emitter(frame) {
        Some(CommandLayer::ClippedGroup)
    } else {
        None
    }
}

fn scroll_group_end(tree: &[u64], position: usize, widgets: &WidgetRegistry) -> usize {
    let root = tree[position];
    let descendants = tree[position + 1..]
        .iter()
        .take_while(|&&id| is_descendant_of(id, root, widgets))
        .count();
    position + 1 + descendants
}

fn is_descendant_of(mut id: u64, root: u64, widgets: &WidgetRegistry) -> bool {
    while let Some(parent) = widgets.get(id).and_then(|frame| frame.parent_id) {
        if parent == root {
            return true;
        }
        id = parent;
    }
    false
}

fn shared_scope(
    owner: &Frame,
    widgets: &WidgetRegistry,
    cache: &mut ScopeCache,
) -> Option<Option<u64>> {
    if is_strata_root_boundary(owner) {
        return None;
    }
    match resolve_scope(owner, widgets, cache) {
        RegionScope::Shared(group) => Some(group),
        RegionScope::SpecialEmitter => None,
    }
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
        || frame.is_frame_buffer
        || frame.clips_children
        || is_scroll_child(frame, parent)
}

pub(super) fn is_scroll_child(frame: &Frame, parent: Option<&Frame>) -> bool {
    parent.is_some_and(|parent| parent.scroll_child_id == Some(frame.id))
}

fn draw_key(owner: &Frame, region: &Frame) -> DrawKey {
    let sublevel = match region.widget_type {
        WidgetType::FontString => 8,
        _ => region.draw_sub_layer,
    };
    (
        owner.frame_strata.as_index(),
        owner.frame_level,
        CommandLayer::Region(region.draw_layer),
        sublevel,
    )
}

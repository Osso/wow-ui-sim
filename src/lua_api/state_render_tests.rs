use super::*;
use crate::widget::{Frame, FrameStrata, WidgetType};

fn test_frame(id: u64, widget_type: WidgetType, parent_id: Option<u64>, visible: bool) -> Frame {
    let mut frame = Frame {
        id,
        widget_type,
        parent_id,
        visible,
        width: 10.0,
        height: 10.0,
        layout_rect: Some(crate::LayoutRect {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        }),
        ..Default::default()
    };
    frame.effective_alpha = if visible { 1.0 } else { 0.0 };
    frame
}

fn register_child(
    state: &mut SimState,
    id: u64,
    widget_type: WidgetType,
    parent_id: u64,
    visible: bool,
) {
    state
        .widgets
        .register(test_frame(id, widget_type, Some(parent_id), visible));
    state.widgets.add_child(parent_id, id);
}

fn dependency_layout_fixture(cycle: bool) -> SimState {
    use crate::widget::AnchorPoint;
    let mut state = SimState::default();
    state
        .widgets
        .register(test_frame(1, WidgetType::Frame, None, true));
    register_child(&mut state, 2, WidgetType::Frame, 1, true);
    register_child(&mut state, 3, WidgetType::Frame, 1, true);
    let target = if cycle { 3 } else { 1 };
    set_dependency_anchor(&mut state, 2, target, AnchorPoint::TopLeft, (10.0, -20.0));
    set_dependency_anchor(&mut state, 3, 2, AnchorPoint::BottomRight, (30.0, -40.0));
    state
}

fn set_dependency_anchor(
    state: &mut SimState,
    id: u64,
    target: usize,
    point: crate::widget::AnchorPoint,
    (x, y): (f32, f32),
) {
    state.widgets.get_mut(id).unwrap().set_point(
        crate::widget::AnchorPoint::TopLeft,
        Some(target),
        point,
        x,
        y,
    );
}

fn resolve_dependency_layout(state: &mut SimState, cache: &mut crate::layout::LayoutCache) {
    for id in [3, 2, 1] {
        SimState::recompute_layout_subtree(&mut state.widgets, id, 1024.0, 768.0, cache);
    }
}

#[test]
fn bulk_layout_dependency_storage_matches_sparse_recomputation() {
    for cycle in [false, true] {
        let mut expected = dependency_layout_fixture(cycle);
        let mut actual = dependency_layout_fixture(cycle);
        use crate::widget::AnchorPoint::TopLeft;
        // Resolving 3 first memoizes 2 without walking its other dependent, child 4.
        for state in [&mut expected, &mut actual] {
            register_child(state, 4, WidgetType::Button, 2, true);
            set_dependency_anchor(state, 4, 2, TopLeft, (5.0, -6.0));
            state.widgets.get_mut(4).unwrap().layout_rect = None;
        }
        let mut reference = crate::layout::LayoutCache::default();
        let mut bulk = crate::layout::LayoutCache::for_bulk(&actual.widgets, 3);
        resolve_dependency_layout(&mut expected, &mut reference);
        resolve_dependency_layout(&mut actual, &mut bulk);
        assert!(expected.widgets.get(4).unwrap().layout_rect.is_some());
        for id in [1, 2, 3, 4] {
            let expected = expected.widgets.get(id).unwrap();
            let actual = actual.widgets.get(id).unwrap();
            assert_eq!(actual.layout_rect, expected.layout_rect);
            assert_eq!(actual.rect_valid, expected.rect_valid);
            assert_eq!(actual.anchor_invalidated, expected.anchor_invalidated);
        }
    }
}

#[test]
fn shorter_anchor_path_reaches_beyond_previous_depth_limit() {
    use crate::widget::AnchorPoint::TopLeft;
    let mut state = SimState::default();
    let mut cache = crate::layout::LayoutCache::default();
    state
        .widgets
        .register(test_frame(1, WidgetType::Frame, None, true));
    register_child(&mut state, 2, WidgetType::Frame, 1, true);
    set_dependency_anchor(&mut state, 2, 1, TopLeft, (1.0, 0.0));
    for id in 3..=20 {
        register_child(&mut state, id, WidgetType::Frame, 1, true);
        set_dependency_anchor(&mut state, id, (id - 1) as usize, TopLeft, (1.0, 0.0));
        state.widgets.add_anchor_dependent(id - 1, id);
    }
    let x = |state: &SimState| state.widgets.get(20).unwrap().layout_rect.unwrap().x;
    SimState::recompute_anchor_dependents(&mut state.widgets, 2, 1024.0, 768.0, &mut cache, 0);
    assert_eq!(x(&state), 0.0);
    SimState::recompute_anchor_dependents(&mut state.widgets, 3, 1024.0, 768.0, &mut cache, 0);
    assert_eq!(x(&state), 19.0);
}

fn medium_bucket(state: &mut SimState) -> Vec<u64> {
    state
        .get_strata_buckets()
        .unwrap()
        .get(FrameStrata::Medium.as_index())
        .cloned()
        .unwrap_or_default()
}

fn equal_level_regions() -> SimState {
    use crate::widget::DrawLayer;
    let mut state = SimState::default();
    state
        .widgets
        .register(test_frame(1, WidgetType::Frame, None, true));
    register_child(&mut state, 2, WidgetType::Frame, 1, true);
    for (id, parent, layer, sublevel) in [
        (3, 1, DrawLayer::Background, 0),
        (4, 2, DrawLayer::Background, -5),
        (5, 1, DrawLayer::Overlay, -2),
        (6, 2, DrawLayer::Artwork, 7),
    ] {
        let mut region = test_frame(id, WidgetType::Texture, Some(parent), true);
        region.draw_layer = layer;
        region.draw_sub_layer = sublevel;
        state.widgets.register(region);
        state.widgets.add_child(parent, id);
    }
    state
}

fn texture_order(bucket: &[u64]) -> Vec<u64> {
    bucket
        .iter()
        .copied()
        .filter(|id| (3..=6).contains(id))
        .collect()
}

#[test]
fn sparse_ancestor_visibility_and_raised_group_order_survive_rebuild() {
    let mut state = SimState::default();
    let mut root = test_frame(1, WidgetType::Frame, None, true);
    root.name = Some("UIParent".into());
    state.widgets.register(root);
    let panel = u64::MAX - 1;
    register_child(&mut state, panel, WidgetType::Frame, 1, true);
    register_child(&mut state, 2, WidgetType::Frame, panel, true);
    register_child(&mut state, 3, WidgetType::Texture, 2, true);
    register_child(&mut state, 4, WidgetType::Frame, 1, true);
    state.set_frame_toplevel(panel, true);
    state.raise_frame(panel);
    let initial = medium_bucket(&mut state);
    assert_eq!(initial, vec![4, panel, 2, 3]);
    state.set_frame_visible(panel, false);
    state.invalidate_strata_buckets();
    assert_eq!(medium_bucket(&mut state), vec![4]);
    state.set_frame_visible(panel, true);
    state.invalidate_strata_buckets();
    assert_eq!(medium_bucket(&mut state), initial);
}

#[test]
fn same_level_parent_and_child_regions_sort_by_layer_then_sublevel() {
    let mut state = equal_level_regions();
    assert_eq!(texture_order(&medium_bucket(&mut state)), vec![4, 3, 6, 5]);
}

#[test]
fn equal_level_regions_share_order_across_ordinary_roots() {
    use crate::widget::DrawLayer;
    let mut state = equal_level_regions();
    state
        .widgets
        .register(test_frame(7, WidgetType::Frame, None, true));
    register_child(&mut state, 8, WidgetType::Texture, 7, true);
    register_child(&mut state, 9, WidgetType::FontString, 7, true);
    let texture = state.widgets.get_mut(8).unwrap();
    texture.draw_layer = DrawLayer::Background;
    texture.draw_sub_layer = -7;
    let bucket = medium_bucket(&mut state);
    let regions: Vec<_> = bucket
        .into_iter()
        .filter(|id| ![1, 2, 7].contains(id))
        .collect();
    assert_eq!(regions, vec![8, 4, 3, 6, 9, 5]);
}

#[test]
fn equal_level_regions_do_not_interleave_across_nested_render_groups() {
    // At an equal key the group is below the regions of all other frames.
    for group in ["top-level", "flattened", "frame-buffer", "clipped"] {
        let mut state = equal_level_regions();
        let child = state.widgets.get_mut(2).unwrap();
        match group {
            "top-level" => child.toplevel = true,
            "flattened" => child.flattens_render_layers = true,
            "frame-buffer" => child.is_frame_buffer = true,
            "clipped" => child.clips_children = true,
            _ => unreachable!(),
        }
        assert_eq!(
            texture_order(&medium_bucket(&mut state)),
            vec![4, 6, 3, 5],
            "{group}"
        );
    }
}

#[test]
fn scroll_child_group_compares_its_own_level_to_outer_regions() {
    for (level, expected) in [
        (1, vec![4, 6, 3, 5]),
        (2, vec![4, 6, 3, 5]),
        (3, vec![3, 5, 4, 6]),
    ] {
        let mut state = equal_level_regions();
        let parent = state.widgets.get_mut(1).unwrap();
        parent.frame_level = 2;
        parent.scroll_child_id = Some(2);
        state.widgets.get_mut(2).unwrap().frame_level = level;
        assert_eq!(
            texture_order(&medium_bucket(&mut state)),
            expected,
            "group level {level}"
        );
    }
}

#[test]
fn equal_level_region_visibility_merge_matches_full_rebuild() {
    let mut state = equal_level_regions();
    let initial = medium_bucket(&mut state);
    for (visible, expected) in [(false, vec![3, 6, 5]), (true, vec![4, 3, 6, 5])] {
        state.set_frame_visible(4, visible);
        assert!(
            state.strata_buckets.is_some(),
            "must keep the cached bucket"
        );
        let repaired = medium_bucket(&mut state);
        assert_eq!(texture_order(&repaired), expected);
        state.invalidate_strata_buckets();
        assert_eq!(repaired, medium_bucket(&mut state));
    }
    assert_eq!(medium_bucket(&mut state), initial);
}

#[test]
fn raised_toplevel_root_keeps_cross_strata_descendants_in_one_segment() {
    let mut state = SimState::default();

    let mut ui_parent = test_frame(1, WidgetType::Frame, None, true);
    ui_parent.name = Some("UIParent".to_string());
    state.widgets.register(ui_parent);

    let mut panel_root = test_frame(10, WidgetType::Frame, Some(1), true);
    panel_root.name = Some("PanelRoot".to_string());
    panel_root.frame_level = 1;
    state.widgets.register(panel_root);
    state.widgets.add_child(1, 10);
    state.set_frame_toplevel(10, true);
    state.raise_frame(10);

    let mut low_wrapper = test_frame(11, WidgetType::Frame, Some(10), true);
    low_wrapper.frame_strata = FrameStrata::Low;
    state.widgets.register(low_wrapper);
    state.widgets.add_child(10, 11);

    let mut lower_descendant = test_frame(12, WidgetType::Frame, Some(11), true);
    lower_descendant.frame_level = 1;
    state.widgets.register(lower_descendant);
    state.widgets.add_child(11, 12);

    let mut higher_descendant = test_frame(13, WidgetType::Frame, Some(11), true);
    higher_descendant.frame_level = 20;
    state.widgets.register(higher_descendant);
    state.widgets.add_child(11, 13);

    let mut independent_root = test_frame(20, WidgetType::Frame, None, true);
    independent_root.frame_level = 7;
    state.widgets.register(independent_root);

    assert_eq!(medium_bucket(&mut state), vec![20, 11, 10, 12, 13]);
}

#[test]
fn explicit_raise_does_not_move_lower_level_frame_above_higher_level_frame() {
    let mut state = SimState::default();

    let mut lower = test_frame(30, WidgetType::Frame, None, true);
    lower.frame_level = 1;
    state.widgets.register(lower);

    let mut higher = test_frame(31, WidgetType::Frame, None, true);
    higher.frame_level = 7;
    state.widgets.register(higher);

    state.raise_frame(30);

    assert_eq!(medium_bucket(&mut state), vec![30, 31]);
}

#[test]
fn repeated_toplevel_hide_show_moves_latest_panel_segment_to_top() {
    let mut state = SimState::default();

    let mut ui_parent = test_frame(1, WidgetType::Frame, None, true);
    ui_parent.name = Some("UIParent".to_string());
    state.widgets.register(ui_parent);

    let mut first_panel = test_frame(40, WidgetType::Frame, Some(1), true);
    first_panel.frame_level = 1;
    state.widgets.register(first_panel);
    state.widgets.add_child(1, 40);
    state.set_frame_toplevel(40, true);
    state.raise_frame(40);

    let mut second_panel = test_frame(41, WidgetType::Frame, Some(1), true);
    second_panel.frame_level = 1;
    state.widgets.register(second_panel);
    state.widgets.add_child(1, 41);
    state.set_frame_toplevel(41, true);
    state.raise_frame(41);

    let mut regular = test_frame(42, WidgetType::Frame, Some(1), true);
    regular.frame_level = 7;
    state.widgets.register(regular);
    state.widgets.add_child(1, 42);

    assert_eq!(medium_bucket(&mut state), vec![42, 40, 41]);

    state.set_frame_visible(40, false);
    state.set_frame_visible(40, true);

    assert_eq!(medium_bucket(&mut state), vec![42, 41, 40]);
}

#[test]
fn nearest_active_toplevel_ancestor_owns_nested_segment() {
    let mut state = SimState::default();

    let mut ui_parent = test_frame(1, WidgetType::Frame, None, true);
    ui_parent.name = Some("UIParent".to_string());
    state.widgets.register(ui_parent);

    let outer = test_frame(50, WidgetType::Frame, Some(1), true);
    state.widgets.register(outer);
    state.widgets.add_child(1, 50);

    let mut low_wrapper = test_frame(51, WidgetType::Frame, Some(50), true);
    low_wrapper.frame_strata = FrameStrata::Low;
    state.widgets.register(low_wrapper);
    state.widgets.add_child(50, 51);

    let inner = test_frame(52, WidgetType::Frame, Some(51), true);
    state.widgets.register(inner);
    state.widgets.add_child(51, 52);
    state.set_frame_toplevel(52, true);
    state.raise_frame(52);

    register_child(&mut state, 53, WidgetType::Frame, 52, true);
    state.set_frame_toplevel(50, true);
    state.raise_frame(50);

    let mut regular = test_frame(54, WidgetType::Frame, Some(1), true);
    regular.frame_level = 7;
    state.widgets.register(regular);
    state.widgets.add_child(1, 54);

    // Members of the outer group sort by strata, then raised value: the LOW
    // wrapper, the nested group with its older value, then the raised root.
    assert_eq!(medium_bucket(&mut state), vec![54, 51, 52, 53, 50]);
}

#[test]
fn show_visible_region_merges_into_the_cached_buckets() {
    let mut state = SimState::default();
    state
        .widgets
        .register(test_frame(1, WidgetType::Frame, None, true));
    register_child(&mut state, 2, WidgetType::Texture, 1, true);
    register_child(&mut state, 3, WidgetType::Texture, 1, false);
    register_child(&mut state, 4, WidgetType::Frame, 1, true);
    register_child(&mut state, 5, WidgetType::Texture, 4, true);
    register_child(&mut state, 6, WidgetType::FontString, 1, true);

    assert_eq!(medium_bucket(&mut state), vec![4, 1, 5, 2, 6]);
    assert!(state.strata_buckets.is_some());

    state.set_frame_visible(3, true);

    assert!(state.strata_buckets.is_some());
    // The region that was shown last is on top of the regions of its frame.
    assert_eq!(medium_bucket(&mut state), vec![4, 1, 5, 2, 3, 6]);
}

#[test]
fn show_visible_child_frame_merges_its_subtree_into_the_cached_buckets() {
    let mut state = SimState::default();
    state
        .widgets
        .register(test_frame(10, WidgetType::Frame, None, true));
    register_child(&mut state, 11, WidgetType::Texture, 10, true);
    register_child(&mut state, 12, WidgetType::Frame, 10, false);
    register_child(&mut state, 13, WidgetType::Texture, 12, true);
    register_child(&mut state, 14, WidgetType::FontString, 10, true);

    assert_eq!(medium_bucket(&mut state), vec![10, 11, 14]);
    assert!(state.strata_buckets.is_some());

    state.set_frame_visible(12, true);

    assert!(state.strata_buckets.is_some());
    assert_eq!(medium_bucket(&mut state), vec![12, 10, 13, 11, 14]);
}

#[test]
fn show_root_frame_merges_into_the_cached_buckets() {
    let mut state = SimState::default();
    state
        .widgets
        .register(test_frame(20, WidgetType::Frame, None, false));
    let _ = medium_bucket(&mut state);

    state.set_frame_visible(20, true);

    assert!(state.strata_buckets.is_some());
    assert_eq!(medium_bucket(&mut state), vec![20]);
}

#[test]
fn show_tooltip_merges_into_the_cached_buckets() {
    let mut state = SimState::default();
    state
        .widgets
        .register(test_frame(30, WidgetType::Frame, None, true));

    let mut tooltip = test_frame(31, WidgetType::GameTooltip, Some(30), false);
    tooltip.frame_strata = FrameStrata::Tooltip;
    state.widgets.register(tooltip);
    state.widgets.add_child(30, 31);

    let _ = state.get_strata_buckets();
    assert!(state.strata_buckets.is_some());

    state.set_frame_visible(31, true);

    assert!(
        state.strata_buckets.is_some(),
        "showing a tooltip should merge it into the tooltip bucket without full invalidation"
    );
    let tooltip_bucket = state
        .strata_buckets
        .as_ref()
        .unwrap()
        .get(FrameStrata::Tooltip.as_index())
        .unwrap();
    assert!(
        tooltip_bucket.contains(&31),
        "shown tooltip should be present in the cached tooltip bucket"
    );
}

#[test]
fn higher_level_modal_covers_nested_text_after_repeated_show() {
    let mut state = SimState::default();
    for (id, kind, parent, level) in [
        (1, WidgetType::Frame, None, 0),
        (10, WidgetType::Frame, Some(1), 1),
        (11, WidgetType::ScrollFrame, Some(10), 2),
        (12, WidgetType::Frame, Some(11), 3),
        (13, WidgetType::FontString, Some(12), 0),
        (20, WidgetType::Frame, Some(10), 21),
        (21, WidgetType::Texture, Some(20), 0),
        (22, WidgetType::FontString, Some(20), 0),
    ] {
        let mut frame = test_frame(id, kind, parent, true);
        frame.frame_level = level;
        if id == 1 {
            frame.name = Some("UIParent".into());
        }
        state.widgets.register(frame);
        if let Some(parent) = parent {
            state.widgets.add_child(parent, id);
        }
    }
    state.set_frame_toplevel(10, true);
    state.raise_frame(10);
    for _ in 0..3 {
        let bucket = medium_bucket(&mut state);
        let position = |id| bucket.iter().rposition(|&value| value == id).unwrap();
        assert!(
            position(13) < position(21),
            "modal must cover lower text: {bucket:?}"
        );
        assert!(
            position(21) < position(22),
            "modal label must stay visible: {bucket:?}"
        );
        state.set_frame_visible(20, false);
        assert!(!medium_bucket(&mut state).contains(&21));
        state.set_frame_visible(20, true);
    }
}

#[test]
fn early_invalid_resolution_keeps_dirty_mark_until_target_recovers() {
    use crate::widget::AnchorPoint::TopLeft;
    let mut state = SimState::default();
    state
        .widgets
        .register(test_frame(1, WidgetType::Frame, None, true));
    register_child(&mut state, 2, WidgetType::Frame, 1, true);
    register_child(&mut state, 3, WidgetType::Frame, 2, true);
    // Parent anchored to a missing frame; child anchored to the parent.
    set_dependency_anchor(&mut state, 2, 999, TopLeft, (0.0, 0.0));
    set_dependency_anchor(&mut state, 3, 2, TopLeft, (10.0, -20.0));
    for id in [2, 3] {
        state.widgets.get_mut(id).unwrap().layout_rect = None;
        state.widgets.mark_rect_dirty(id);
    }
    // Early read resolves against the missing target; then it recovers
    // without any setter touching the dependent.
    let mut cache = crate::layout::LayoutCache::default();
    SimState::recompute_layout_subtree(&mut state.widgets, 2, 1024.0, 768.0, &mut cache);
    assert!(!state.widgets.get(3).unwrap().rect_valid);
    state.widgets.get_mut(2).unwrap().anchors[0].relative_to_id = Some(1);
    state.ensure_layout_rects();
    let child = state.widgets.get(3).unwrap();
    assert!(
        child.rect_valid,
        "child must re-resolve after target recovers"
    );
    assert_eq!(child.layout_rect.unwrap().x, 10.0);
    assert_eq!(child.layout_rect.unwrap().y, 20.0);
}

fn external_dependent_fixture() -> SimState {
    use crate::widget::AnchorPoint::TopLeft;
    let mut state = SimState::default();
    state
        .widgets
        .register(test_frame(1, WidgetType::Frame, None, true));
    for (id, parent) in [(5, 1), (2, 1), (3, 2), (4, 1)] {
        register_child(&mut state, id, WidgetType::Frame, parent, true);
    }
    // C(3) is P(2)'s child but anchored to independent 5; S(4) anchors to C.
    set_dependency_anchor(&mut state, 5, 1, TopLeft, (100.0, -50.0));
    set_dependency_anchor(&mut state, 3, 5, TopLeft, (10.0, -20.0));
    set_dependency_anchor(&mut state, 4, 3, TopLeft, (7.0, -3.0));
    state.widgets.add_anchor_dependent(5, 3);
    state.widgets.add_anchor_dependent(3, 4);
    state
}

#[test]
fn settled_child_retirement_updates_external_sibling_dependent() {
    let mut state = external_dependent_fixture();
    // test_frame pre-seeds rects; clear seeds and settle 5 -> C -> S.
    for id in [1, 2, 3, 4, 5] {
        state.widgets.get_mut(id).unwrap().layout_rect = None;
        state.widgets.mark_rect_dirty(id);
    }
    state.ensure_layout_rects();
    assert_eq!(state.widgets.get(4).unwrap().layout_rect.unwrap().x, 117.0);
    state.widgets.get_mut(3).unwrap().anchors[0].x_offset = 110.0;
    state.widgets.mark_rect_dirty(2);
    state.widgets.mark_rect_dirty(3);
    // Resolve P twice with fresh caches (early geometry reads): the first
    // stores C's changed rect, the second must not retire C's mark.
    for _ in 0..2 {
        let mut cache = crate::layout::LayoutCache::default();
        SimState::recompute_layout_subtree(&mut state.widgets, 2, 1024.0, 768.0, &mut cache);
    }
    let moved = state.widgets.get(3).unwrap().layout_rect.unwrap();
    assert_eq!((moved.x, moved.y), (210.0, 70.0));
    state.ensure_layout_rects();
    let after = state.widgets.get(4).unwrap().layout_rect.unwrap();
    assert_eq!(after.x, 217.0, "external dependent must follow C");
    assert_eq!(after.y, 73.0);
    // Repeat pass reaches fixpoint: no residual dirty work remains.
    state.ensure_layout_rects();
    assert!(!state.widgets.has_pending_layout_work());
    assert_eq!(state.widgets.get(4).unwrap().layout_rect.unwrap().x, 217.0);
}

/// The mark goes out once, when the target becomes valid. A later pass that keeps the
/// target valid and in place adds no work for the dependents.
#[test]
fn target_that_becomes_valid_in_place_marks_dependents_once() {
    let mut state = external_dependent_fixture();
    for id in [1, 2, 3, 4, 5] {
        state.widgets.get_mut(id).unwrap().layout_rect = None;
        state.widgets.mark_rect_dirty(id);
    }
    state.ensure_layout_rects();
    let rect = state.widgets.get(3).unwrap().layout_rect;
    let dependent_marked = |state: &mut SimState| {
        state.widgets.mark_rect_dirty(3);
        let mut cache = crate::layout::LayoutCache::default();
        SimState::recompute_layout_subtree(&mut state.widgets, 3, 1024.0, 768.0, &mut cache);
        assert_eq!(state.widgets.get(3).unwrap().layout_rect, rect);
        state.widgets.is_rect_dirty(4)
    };
    assert!(!dependent_marked(&mut state), "a valid target in place");
    state.widgets.get_mut(3).unwrap().rect_valid = false;
    assert!(dependent_marked(&mut state), "the target became valid");
    state.ensure_layout_rects();
    assert!(!dependent_marked(&mut state), "and stays valid");
}

/// Takes the points of the target 5, runs `query` and one layout pass. Returns the
/// ids to draw again and the ids for the hit grid; the regions 3 and 4 behind the
/// target have moved.
fn marks_after_target_lost_its_points(query: impl Fn(&mut SimState)) -> [FxHashSet<u64>; 2] {
    let mut state = external_dependent_fixture();
    for id in [1, 2, 3, 4, 5] {
        state.widgets.get_mut(id).unwrap().layout_rect = None;
        state.widgets.mark_rect_dirty(id);
    }
    state.ensure_layout_rects();
    let rects = |state: &SimState| [3, 4].map(|id| state.widgets.get(id).unwrap().layout_rect);
    let before = rects(&state);
    state.widgets.get_mut(5).unwrap().anchors.clear();
    state.widgets.mark_rect_dirty(5);
    let _ = state.widgets.take_render_dirty_with_ids();
    state.widgets.drain_hit_grid_dirty();
    query(&mut state);
    state.ensure_layout_rects();
    let after = rects(&state);
    assert!(before[0] != after[0] && before[1] != after[1], "both moved");
    let (_, ids) = state.widgets.take_render_dirty_with_ids();
    let hits = state.widgets.drain_hit_grid_dirty();
    [ids.expect("a list of ids"), hits]
}

/// A target without points has no valid rect and marks no dependents. The regions
/// behind it move in the same pass, so they are drawn and hit-tested again.
#[test]
fn regions_behind_a_target_without_points_are_drawn_again() {
    for ids in marks_after_target_lost_its_points(|_| ()) {
        assert!(ids.contains(&3) && ids.contains(&4), "{ids:?}");
    }
}

/// A geometry getter stores the new rect before the pass, which then sees no change.
#[test]
fn a_moved_region_that_a_script_measured_is_drawn_again() {
    let [ids, _] = marks_after_target_lost_its_points(|state| state.resolve_queried_layout(3));
    assert!(ids.contains(&3) && ids.contains(&4), "{ids:?}");
}

fn pending_anchor_chain() -> SimState {
    use crate::widget::AnchorPoint::TopLeft;
    let mut state = SimState::default();
    // One initial subtree, still pending layout: 2 anchors to 1 and the
    // dependent 3 anchors to 2 inside the same subtree.
    for (id, parent) in [(1, None), (2, Some(1)), (3, Some(2))] {
        let mut frame = test_frame(id, WidgetType::Frame, parent, true);
        frame.layout_rect = None;
        state.widgets.register(frame);
        if let Some(parent_id) = parent {
            state.widgets.add_child(parent_id, id);
        }
    }
    set_dependency_anchor(&mut state, 2, 1, TopLeft, (0.0, 0.0));
    set_dependency_anchor(&mut state, 3, 2, TopLeft, (10.0, -20.0));
    state.widgets.add_anchor_dependent(2, 3);
    state
}

/// Take or give the point of the target 2. It stands at the origin of its parent,
/// where a frame without points is computed too: only the validity changes.
fn set_target_point(state: &mut SimState, placed: bool) {
    if placed {
        let point = crate::widget::AnchorPoint::TopLeft;
        set_dependency_anchor(state, 2, 1, point, (0.0, 0.0));
    } else {
        state.widgets.get_mut(2).unwrap().anchors.clear();
    }
    state.widgets.mark_anchor_rect_dirty(2);
}

/// Changes the point of the target, runs `query` and one layout pass. The region 3
/// behind the target keeps its rectangle and must be marked for draw and hit grid.
#[track_caller]
fn assert_validity_change_marks(state: &mut SimState, placed: bool, query: impl Fn(&mut SimState)) {
    let _ = state.widgets.take_render_dirty_with_ids();
    state.widgets.drain_hit_grid_dirty();
    let rect = state.widgets.get(3).unwrap().layout_rect;
    set_target_point(state, placed);
    query(state);
    state.ensure_layout_rects();
    let region = state.widgets.get(3).unwrap();
    assert_eq!((region.layout_rect, region.rect_valid), (rect, placed));
    let (_, drawn) = state.widgets.take_render_dirty_with_ids();
    assert!(drawn.expect("a list of ids").contains(&3), "draw");
    assert!(state.widgets.drain_hit_grid_dirty().contains(&3), "hits");
}

#[test]
fn a_region_that_changes_only_its_validity_is_drawn_and_hit_tested_again() {
    let queries: [fn(&mut SimState); 3] = [
        |_| (),
        |state| state.resolve_queried_layout(2),
        |state| {
            state.resolve_queried_layout(2);
            state.resolve_queried_layout(3);
        },
    ];
    let mut state = pending_anchor_chain();
    state.ensure_layout_rects();
    for lost in queries {
        for returned in queries {
            assert_validity_change_marks(&mut state, false, lost);
            assert_validity_change_marks(&mut state, true, returned);
        }
    }
}

/// The script measured the new region, so no pass visits it before it loses its place.
#[test]
fn a_region_measured_before_its_first_pass_is_marked_when_it_loses_its_place() {
    let mut state = pending_anchor_chain();
    for id in [1, 2, 3] {
        state.resolve_queried_layout(id);
    }
    state.ensure_layout_rects();
    assert_validity_change_marks(&mut state, false, |_| ());
}

#[test]
fn a_query_that_changes_nothing_marks_nothing() {
    let mut state = pending_anchor_chain();
    state.ensure_layout_rects();
    let _ = state.widgets.take_render_dirty_with_ids();
    state.widgets.drain_hit_grid_dirty();
    state.resolve_queried_layout(3);
    assert!(!state.widgets.has_dirty_frames());
    assert!(state.widgets.drain_hit_grid_dirty().is_empty());
    assert!(state.pending_hit_grid_changes.is_empty());
    assert!(!state.widgets.has_pending_layout_work());
}

#[test]
fn bulk_initial_layout_does_not_spuriously_requeue_pending_dependent_visual_dirty() {
    let mut state = pending_anchor_chain();
    // Drain the initial render dirty before the bulk pass; settling the
    // already-pending dependent during that pass is not an external move.
    let _ = state.widgets.take_render_dirty_with_ids();
    state.ensure_layout_rects();
    let (mask, ids) = state.widgets.take_render_dirty_with_ids();
    assert_eq!(
        mask, 0,
        "bulk initial layout spuriously re-queued visual dirty for pending dependent 3: {ids:?}"
    );
    assert!(
        ids.as_ref().is_none_or(|ids| !ids.contains(&3)),
        "pending dependent 3 must not be re-queued when settled in the same pass"
    );
    // Preserve valid visual dirty: a genuine external move of the anchor
    // target after settlement must still dirty the dependent.
    state.widgets.get_mut(2).unwrap().anchors[0].x_offset = 50.0;
    state.widgets.mark_rect_dirty(2);
    state.ensure_layout_rects();
    let (mask, ids) = state.widgets.take_render_dirty_with_ids();
    assert_ne!(mask, 0, "external target move must queue visual dirty");
    assert!(
        ids.as_ref().is_some_and(|ids| ids.contains(&3)),
        "external move of target 2 must dirty dependent 3: {ids:?}"
    );
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn frame_valid(env: &crate::lua_api::WowLuaEnv, name: &str) -> bool {
    let state = env.state();
    let sim = state.borrow();
    let id = sim.widgets.get_id_by_name(name).unwrap();
    sim.widgets.get(id).unwrap().rect_valid
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn hidden_work_setup(depth: usize) -> String {
    let mut setup = String::from(
        "HiddenWork = {}\nlocal previous = CreateFrame('Frame', 'HiddenWorkRoot', UIParent)\nprevious:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 10, -10)\n",
    );
    for index in 1..=depth {
        setup.push_str(&format!(
            "local f{index}=CreateFrame('Frame','HiddenWorkFrame{index}',UIParent)\nf{index}:SetSize(100,20)\nf{index}:SetPoint('LEFT',previous,'RIGHT',0,0)\nHiddenWork[{index}]=f{index}\nprevious=f{index}\n"
        ));
    }
    setup
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn hidden_work_dirty_script(depth: usize) -> String {
    let mut dirty = String::from("HiddenWorkRoot:Hide()\n");
    for index in 1..=depth {
        dirty.push_str(&format!(
            "HiddenWork[{index}]:Hide()\nHiddenWork[{index}]:SetWidth({})\n",
            110 + index
        ));
    }
    dirty.push_str("HiddenWorkRoot:SetWidth(120)\n");
    dirty
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn assert_hidden_work_invalid(env: &crate::lua_api::WowLuaEnv, depth: usize) {
    for index in 1..=depth {
        let name = format!("HiddenWorkFrame{index}");
        assert!(!frame_valid(env, &name), "{name} must stay invalid");
    }
    assert!(!frame_valid(env, "HiddenWorkRoot"));
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn assert_shared_relation_work(env: &crate::lua_api::WowLuaEnv, depth: usize) {
    env.state()
        .borrow()
        .widgets
        .heartbeat_relation_visits
        .set(0);
    env.fire_on_update(0.016).unwrap();
    let first = env.state().borrow().widgets.heartbeat_relation_visits.get();
    assert!(first > 0, "heartbeat must evaluate pending hidden roots");
    assert!(
        first <= 2 * (depth as u64 + 1),
        "shared reachability visits each root once, got {first}"
    );
    for _ in 0..8 {
        env.fire_on_update(0.016).unwrap();
    }
    assert_eq!(
        env.state().borrow().widgets.heartbeat_relation_visits.get(),
        first,
        "idle ticks must not re-walk deferred hidden roots"
    );
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn heartbeat_hidden_chain_relation_work_is_shared_and_idle_ticks_are_free() {
    const DEPTH: usize = 24;
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.set_screen_size(1024.0, 768.0);
    env.exec(&hidden_work_setup(DEPTH)).unwrap();
    env.state().borrow_mut().ensure_layout_rects();
    env.exec(&hidden_work_dirty_script(DEPTH)).unwrap();
    assert_shared_relation_work(&env, DEPTH);
    assert_hidden_work_invalid(&env, DEPTH);
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn nested_work_setup(depth: usize) -> String {
    let mut setup = String::from(
        "local previous=CreateFrame('Frame','NestedWorkParent',UIParent)\nprevious:SetSize(100,100)\nprevious:SetPoint('TOPLEFT',UIParent,'TOPLEFT',10,-10)\n",
    );
    for index in 1..=depth {
        setup.push_str(&format!(
            "local frame{index}=CreateFrame('Frame','NestedWorkFrame{index}',previous)\nframe{index}:SetSize(100,20)\nframe{index}:Show()\nframe{index}:SetPoint('TOPLEFT',UIParent,'TOPLEFT',0,0)\nprevious=frame{index}\n"
        ));
    }
    setup.push_str(
        "local control=CreateFrame('Frame','NestedWorkControl',UIParent)\ncontrol:SetSize(100,40)\ncontrol:SetPoint('TOPLEFT',UIParent,'TOPLEFT',20,-20)\nassert(control:GetRect())\nlocal driver=CreateFrame('Frame','NestedWorkDriver',UIParent)\ndriver:SetSize(10,10)\ndriver:SetPoint('TOPLEFT',UIParent,'TOPLEFT',0,0)\nNestedWorkTick=0\ndriver:SetScript('OnUpdate',function()\nNestedWorkTick=NestedWorkTick+1\nNestedWorkParent:SetWidth(100+(NestedWorkTick%2))\nNestedWorkControl:SetWidth(100+(NestedWorkTick%2))\nend)\n",
    );
    setup
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn nested_work_env(depth: usize) -> crate::lua_api::WowLuaEnv {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.set_screen_size(1024.0, 768.0);
    env.exec(&nested_work_setup(depth)).unwrap();
    env.state().borrow_mut().ensure_layout_rects();
    env.exec("NestedWorkParent:Hide()").unwrap();
    env
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn run_nested_work_tick(env: &crate::lua_api::WowLuaEnv) -> (u64, u64) {
    {
        let state = env.state();
        let sim = state.borrow();
        sim.widgets.heartbeat_relation_visits.set(0);
        sim.widgets.heartbeat_ancestry_visits.set(0);
    }
    env.fire_on_update(0.016).unwrap();
    let state = env.state();
    let sim = state.borrow();
    (
        sim.widgets.heartbeat_relation_visits.get(),
        sim.widgets.heartbeat_ancestry_visits.get(),
    )
}

/// A new size of the parent does not reach a frame that is anchored to UIParent
/// (answer 372 b).
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn assert_nested_work_state(env: &crate::lua_api::WowLuaEnv, depth: usize) {
    assert!(!frame_valid(env, "NestedWorkParent"));
    for index in 1..=depth {
        let name = format!("NestedWorkFrame{index}");
        assert!(frame_valid(env, &name), "{name} is anchored to UIParent");
    }
    assert!(frame_valid(env, "NestedWorkControl"));
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn nested_hidden_parent_resize_work_scales_linearly_with_depth() {
    const SHALLOW: usize = 16;
    const DEEP: usize = 32;
    let shallow = nested_work_env(SHALLOW);
    let deep = nested_work_env(DEEP);
    let (shallow_rel, shallow_anc) = run_nested_work_tick(&shallow);
    let (deep_rel, deep_anc) = run_nested_work_tick(&deep);
    assert!(shallow_rel > 0 && shallow_anc > 0);
    assert!(
        deep_rel <= 2 * shallow_rel,
        "relation visits must scale linearly: {shallow_rel} -> {deep_rel}"
    );
    assert!(
        deep_anc <= 2 * shallow_anc,
        "ancestry visits must scale linearly: {shallow_anc} -> {deep_anc}"
    );
    for _ in 0..3 {
        run_nested_work_tick(&shallow);
        run_nested_work_tick(&deep);
        assert_nested_work_state(&shallow, SHALLOW);
        assert_nested_work_state(&deep, DEEP);
    }
    let without_tick = nested_work_env(1);
    without_tick.exec("NestedWorkParent:SetWidth(150)").unwrap();
    assert_nested_work_state(&without_tick, 1);
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn line_field_common(count: usize) -> String {
    let mut setup = String::from(
        "local owner=CreateFrame('Frame','LineFieldOwner',UIParent)\nowner:SetSize(10,10)\nowner:SetPoint('TOPLEFT',UIParent,'TOPLEFT',-100,-100)\nowner:Hide()\nlocal hidden=CreateFrame('Frame','LineFieldHidden',UIParent)\nhidden:SetSize(100,20)\nhidden:SetPoint('LEFT',UIParent,'LEFT',50,-200)\nlocal fixed=CreateFrame('Frame','LineFieldFixed',UIParent)\nfixed:SetSize(20,20)\nfixed:SetPoint('LEFT',UIParent,'LEFT',400,-200)\nhidden:Hide()\n",
    );
    for _ in 0..count {
        setup.push_str("local line=owner:CreateLine(nil,'OVERLAY')\nline:SetStartPoint('LEFT',hidden,0,0)\nline:SetEndPoint('LEFT',fixed,0,0)\nline:SetThickness(1)\n");
    }
    setup.push_str("local driver=CreateFrame('Frame','LineFieldDriver',UIParent)\ndriver:SetSize(10,10)\ndriver:SetPoint('TOPLEFT',UIParent,'TOPLEFT',0,0)\nlocal peerA=CreateFrame('Frame','LineFieldPeerA',UIParent)\nlocal peerB=CreateFrame('Frame','LineFieldPeerB',UIParent)\npeerA:Hide()\npeerB:Hide()\nLineFieldTicks=0\n");
    setup
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn line_field_setup(count: usize) -> String {
    let mut setup = line_field_common(count);
    setup.push_str("driver:SetScript('OnUpdate',function(self)\nLineFieldTicks=LineFieldTicks+1\nself.peer=nil\nif LineFieldTicks%2==1 then self.peer=LineFieldPeerB else self.peer=LineFieldPeerA end\nend)\n");
    setup
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn highlight_field_setup(count: usize) -> String {
    let mut setup = line_field_common(count);
    setup.push_str("driver.peerA=LineFieldPeerA\ndriver.peerB=LineFieldPeerB\ndriver:SetScript('OnUpdate',function(self)\nLineFieldTicks=LineFieldTicks+1\nself.HighlightTexture=nil\nif LineFieldTicks%2==1 then self.HighlightTexture=self.peerB else self.HighlightTexture=self.peerA end\nend)\n");
    setup
}
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn line_field_tick_visits(env: &crate::lua_api::WowLuaEnv, ticks: u32) -> u64 {
    env.state()
        .borrow()
        .widgets
        .heartbeat_relation_visits
        .set(0);
    let before: f64 = env.eval("return LineFieldTicks").unwrap();
    for _ in 0..ticks {
        env.fire_on_update(0.016).unwrap();
    }
    let after: f64 = env.eval("return LineFieldTicks").unwrap();
    assert!(
        after - before >= f64::from(ticks),
        "visible driver must run each field-assignment tick"
    );
    env.state().borrow().widgets.heartbeat_relation_visits.get()
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn deferred_line_env(setup: &str, lines: usize) -> crate::lua_api::WowLuaEnv {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.set_screen_size(1024.0, 768.0);
    env.exec(setup).unwrap();
    env.state().borrow_mut().ensure_layout_rects();
    env.exec("LineFieldHidden:SetWidth(200)").unwrap();
    env.state()
        .borrow()
        .widgets
        .heartbeat_relation_visits
        .set(0);
    env.fire_on_update(0.016).unwrap();
    let visits = env.state().borrow().widgets.heartbeat_relation_visits.get();
    assert!(
        visits >= lines as u64,
        "first deferred evaluation must visit the line consumers: {visits}"
    );
    assert!(!frame_valid(&env, "LineFieldHidden"));
    env
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn run_highlight_field_ticks(env: &crate::lua_api::WowLuaEnv, ticks: u32) -> (u64, u64) {
    {
        let state = env.state();
        let sim = state.borrow();
        sim.widgets.heartbeat_relation_visits.set(0);
        sim.widgets.heartbeat_deferred_wakes.set(0);
    }
    let before: f64 = env.eval("return LineFieldTicks").unwrap();
    for _ in 0..ticks {
        env.fire_on_update(0.016).unwrap();
    }
    let after: f64 = env.eval("return LineFieldTicks").unwrap();
    assert!(after - before >= f64::from(ticks));
    let state = env.state();
    let sim = state.borrow();
    (
        sim.widgets.heartbeat_relation_visits.get(),
        sim.widgets.heartbeat_deferred_wakes.get(),
    )
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn highlight_named_unrelated_field_assignment_does_not_wake_deferred_roots() {
    const SHALLOW: usize = 10;
    const DEEP: usize = 20;
    let shallow = deferred_line_env(&highlight_field_setup(SHALLOW), SHALLOW);
    let deep = deferred_line_env(&highlight_field_setup(DEEP), DEEP);
    let (shallow_visits, shallow_wakes) = run_highlight_field_ticks(&shallow, 4);
    let (deep_visits, deep_wakes) = run_highlight_field_ticks(&deep, 4);
    assert_eq!(
        shallow_wakes, 0,
        "unrelated highlight fields must not wake deferred roots"
    );
    assert_eq!(
        deep_wakes, 0,
        "unrelated highlight fields must not wake deferred roots"
    );
    assert_eq!(
        shallow_visits, 0,
        "unrelated highlight fields must not rescan consumers"
    );
    assert_eq!(
        deep_visits, 0,
        "unrelated highlight fields must not rescan consumers"
    );
    assert!(!frame_valid(&shallow, "LineFieldHidden"));
    assert!(!frame_valid(&deep, "LineFieldHidden"));
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn hidden_line_work_is_not_revisited_for_unrelated_field_assignment() {
    const LINES: usize = 24;
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.set_screen_size(1024.0, 768.0);
    env.exec(&line_field_setup(LINES)).unwrap();
    env.state().borrow_mut().ensure_layout_rects();
    env.exec("LineFieldHidden:SetWidth(200)").unwrap();
    env.state()
        .borrow()
        .widgets
        .heartbeat_relation_visits
        .set(0);
    env.fire_on_update(0.016).unwrap();
    let first = env.state().borrow().widgets.heartbeat_relation_visits.get();
    assert!(
        first >= LINES as u64,
        "first deferred evaluation must visit the line consumers: {first}"
    );
    assert!(!frame_valid(&env, "LineFieldHidden"));
    let visits = line_field_tick_visits(&env, 4);
    assert_eq!(visits, 0, "field assignments must not wake deferred roots");
    assert!(!frame_valid(&env, "LineFieldHidden"));
}

#[cfg(feature = "retail-12-1-0")]
fn resize_chain_setup(depth: usize) -> String {
    let mut setup = String::from(
        "local box=CreateFrame('Frame','ResizeChainBox',UIParent)\nbox:SetSize(200,50)\nbox:SetPoint('TOPLEFT',UIParent,'TOPLEFT',100,-100)\nlocal previous=nil\n",
    );
    for index in 1..=depth {
        setup.push_str(&format!(
            "local child{index}=CreateFrame('Frame','ResizeChainChild{index}',box)\nchild{index}:SetSize(100,20)\n"
        ));
        if index == 1 {
            setup.push_str(&format!(
                "child{index}:SetPoint('TOPLEFT',UIParent,'TOPLEFT',0,0)\n"
            ));
        } else {
            setup.push_str(&format!(
                "child{index}:SetPoint('TOPLEFT',child{0},'TOPLEFT',0,0)\n",
                index - 1
            ));
        }
    }
    setup.push_str("assert(box:GetRect())\nResizeChainDriver=CreateFrame('Frame','ResizeChainDriver',UIParent)\nResizeChainDriver:SetSize(10,10)\nResizeChainDriver:SetPoint('TOPLEFT',UIParent,'TOPLEFT',0,0)\nResizeChainTicks=0\nResizeChainDriver:SetScript('OnUpdate',function()\nResizeChainTicks=ResizeChainTicks+1\nResizeChainBox:ResizeToBoundsRect()\nResizeChainWidth=ResizeChainBox:GetWidth(true)\nResizeChainHeight=ResizeChainBox:GetHeight(true)\nend)\n");
    setup
}

#[cfg(feature = "retail-12-1-0")]
fn resize_chain_env(depth: usize) -> crate::lua_api::WowLuaEnv {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.set_screen_size(1024.0, 768.0);
    env.exec(&resize_chain_setup(depth)).unwrap();
    env.state().borrow_mut().ensure_layout_rects();
    let setup_visits = env
        .state()
        .borrow()
        .widgets
        .geometry_pending_chain_nodes
        .get();
    assert!(
        setup_visits > 0,
        "pending-chain counter must observe setup queries"
    );
    env.state()
        .borrow()
        .widgets
        .geometry_pending_chain_nodes
        .set(0);
    env
}

#[cfg(feature = "retail-12-1-0")]
fn resize_chain_work(depth: usize) -> (u64, f64, f64, f64) {
    let env = resize_chain_env(depth);
    env.fire_on_update(0.016).unwrap();
    let visits = env
        .state()
        .borrow()
        .widgets
        .geometry_pending_chain_nodes
        .get();
    let width: f64 = env.eval("return ResizeChainWidth").unwrap();
    let height: f64 = env.eval("return ResizeChainHeight").unwrap();
    let ticks: f64 = env.eval("return ResizeChainTicks").unwrap();
    (visits, width, height, ticks)
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn resize_to_bounds_rect_chain_pending_work_scales_linearly() {
    const SHALLOW: usize = 8;
    const DEEP: usize = 16;
    let (shallow_visits, shallow_w, shallow_h, shallow_ticks) = resize_chain_work(SHALLOW);
    let (deep_visits, deep_w, deep_h, deep_ticks) = resize_chain_work(DEEP);
    assert!(shallow_ticks > 0.0 && deep_ticks > 0.0);
    assert!((shallow_w - 100.0).abs() < 0.01 && (shallow_h - 20.0).abs() < 0.01);
    assert!((deep_w - 100.0).abs() < 0.01 && (deep_h - 20.0).abs() < 0.01);
    assert!(
        deep_visits <= 2 * shallow_visits,
        "pending-chain node visits must scale linearly: {shallow_visits} -> {deep_visits}"
    );
}

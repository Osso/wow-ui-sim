use super::*;
use crate::widget::{Anchor, Frame};

fn make_frame(
    id: u64,
    parent: Option<u64>,
    w: f32,
    h: f32,
    children: Vec<u64>,
    anchors: Vec<Anchor>,
) -> Frame {
    let mut f = Frame::default();
    f.id = id;
    f.parent_id = parent;
    f.width = w;
    f.height = h;
    f.children = children;
    f.anchors = anchors;
    f
}

fn build_three_slice_registry() -> WidgetRegistry {
    let mut reg = WidgetRegistry::new();
    register_ui_parent(&mut reg);
    register_button_frame(&mut reg);
    register_edge_frame(&mut reg, 20, AnchorPoint::Left);
    register_edge_frame(&mut reg, 21, AnchorPoint::Right);
    register_center_frame(&mut reg);
    reg
}

fn register_ui_parent(reg: &mut WidgetRegistry) {
    let mut uip = make_frame(1, None, 1024.0, 768.0, vec![10], vec![]);
    uip.name = Some("UIParent".to_string());
    reg.register(uip);
}

fn register_button_frame(reg: &mut WidgetRegistry) {
    reg.register(make_frame(
        10,
        Some(1),
        200.0,
        36.0,
        vec![20, 21, 22],
        vec![Anchor::from_relative_id(
            AnchorPoint::Center,
            Some(1),
            AnchorPoint::Center,
        )],
    ));
}

fn register_edge_frame(reg: &mut WidgetRegistry, id: u64, point: AnchorPoint) {
    reg.register(make_frame(
        id,
        Some(10),
        32.0,
        39.0,
        vec![],
        vec![Anchor::from_relative_id(point, Some(10), point)],
    ));
}

fn register_center_frame(reg: &mut WidgetRegistry) {
    reg.register(make_frame(
        22,
        Some(10),
        0.0,
        0.0,
        vec![],
        vec![
            Anchor::from_relative_id(AnchorPoint::TopLeft, Some(20), AnchorPoint::TopRight),
            Anchor::from_relative_id(AnchorPoint::BottomRight, Some(21), AnchorPoint::BottomLeft),
        ],
    ));
}

fn layout_result_bits(layout: CachedFrameLayout) -> ([u32; 5], bool, bool) {
    let rect = layout.rect;
    let bits = [rect.x, rect.y, rect.width, rect.height, layout.eff_scale].map(f32::to_bits);
    (bits, layout.rect_valid, layout.anchor_invalidated)
}

#[test]
fn bulk_layout_reuses_exact_geometry_across_anchored_and_missing_frames() {
    let registry = build_three_slice_registry();
    let mut reference = LayoutCache::default();
    let mut bulk = LayoutCache::for_bulk(&registry);
    for id in [22, 20, 21, 10, 1, 0, u64::MAX, 22] {
        let expected = compute_frame_rect_cached(&registry, id, 1024.0, 768.0, &mut reference);
        let actual = compute_frame_rect_cached(&registry, id, 1024.0, 768.0, &mut bulk);
        assert_eq!(layout_result_bits(actual), layout_result_bits(expected));
    }
    reference.remove(&22);
    bulk.remove(&22);
    let expected = compute_frame_rect_cached(&registry, 22, 1024.0, 768.0, &mut reference);
    let actual = compute_frame_rect_cached(&registry, 22, 1024.0, 768.0, &mut bulk);
    assert_eq!(layout_result_bits(actual), layout_result_bits(expected));
}

#[test]
fn test_cross_frame_anchor_center_texture() {
    let registry = build_three_slice_registry();
    let rect = compute_frame_rect(&registry, 22, 1024.0, 768.0);
    assert!(
        rect.width > 100.0,
        "Center width should be ~136, got {}",
        rect.width
    );
    assert!(
        rect.height > 30.0,
        "Center height should be ~39, got {}",
        rect.height
    );
}

#[test]
fn test_nil_relative_to_anchors_multi_anchor_frame_to_screen() {
    let mut registry = WidgetRegistry::new();
    let mut root = make_frame(1, None, 1024.0, 768.0, vec![2], vec![]);
    root.name = Some("UIParent".to_string());
    registry.register(root);
    let mut frame = make_frame(
        2,
        Some(1),
        100.0,
        40.0,
        vec![],
        vec![
            Anchor::from_relative_id(AnchorPoint::TopLeft, None, AnchorPoint::TopLeft),
            Anchor::from_relative_id(AnchorPoint::BottomRight, None, AnchorPoint::BottomRight),
        ],
    );
    frame.anchors[0].x_offset = 10.0;
    frame.anchors[0].y_offset = -20.0;
    frame.anchors[1].x_offset = -30.0;
    frame.anchors[1].y_offset = 40.0;
    registry.register(frame);

    let rect = compute_frame_rect(&registry, 2, 1024.0, 768.0);
    assert_eq!(rect.x, 10.0);
    assert_eq!(rect.y, 20.0);
    assert_eq!(rect.width, 984.0);
    assert_eq!(rect.height, 708.0);
}

#[test]
fn parent_anchor_status_tracks_invalid_then_restored_parent() {
    let mut registry = build_three_slice_registry();
    let parent = registry.get_mut(10).unwrap();
    parent.anchors[0].relative_to_id = Some(999);
    let invalid =
        compute_frame_rect_cached(&registry, 20, 1024.0, 768.0, &mut LayoutCache::default());
    assert!(!invalid.rect_valid);
    let parent = registry.get_mut(10).unwrap();
    parent.anchors[0].relative_to_id = Some(1);
    let valid =
        compute_frame_rect_cached(&registry, 20, 1024.0, 768.0, &mut LayoutCache::default());
    assert!(valid.rect_valid);
    assert!(!valid.anchor_invalidated);
    assert_eq!(valid.rect.width, 32.0);
    assert_eq!(valid.rect.height, 39.0);
    assert_eq!(valid.rect.x, 412.0);
}

#[test]
fn opposite_parent_corners_with_crossed_edges_give_size_zero_in_both_orders() {
    let mut registry = WidgetRegistry::new();
    register_ui_parent(&mut registry);
    let mut left =
        Anchor::from_relative_id(AnchorPoint::TopLeft, Some(1), AnchorPoint::BottomRight);
    left.x_offset = -4.0;
    left.y_offset = 2.0;
    let right = Anchor::from_relative_id(AnchorPoint::BottomRight, None, AnchorPoint::TopLeft);
    registry.register(make_frame(
        2,
        Some(1),
        123.0,
        456.0,
        vec![],
        vec![left, right],
    ));
    for _ in 0..2 {
        let rect = compute_frame_rect(&registry, 2, 1024.0, 768.0);
        assert_eq!((rect.x, rect.y), (1020.0, 0.0));
        assert_eq!((rect.width, rect.height), (0.0, 0.0));
        registry.get_mut(2).unwrap().anchors.reverse();
    }
}

#[test]
fn duplicate_left_edge_uses_frame_point_priority_not_anchor_order() {
    for points in [
        [AnchorPoint::TopLeft, AnchorPoint::BottomLeft],
        [AnchorPoint::BottomLeft, AnchorPoint::TopLeft],
    ] {
        let rect = compute_duplicate_left_edge_rect(points);

        assert_eq!(rect.x, 18.0);
        assert_eq!(rect.width, 199.0);
        assert_eq!(rect.y, 76.0);
        assert_eq!(rect.height, 602.0);
    }
}

fn compute_duplicate_left_edge_rect(points: [AnchorPoint; 2]) -> LayoutRect {
    let mut registry = WidgetRegistry::new();
    registry.register(make_frame(1, None, 920.0, 724.0, vec![2], vec![]));
    let anchors = points.map(duplicate_left_anchor).to_vec();
    registry.register(make_frame(2, Some(1), 199.0, 569.0, vec![], anchors));
    compute_frame_rect(&registry, 2, 920.0, 724.0)
}

fn duplicate_left_anchor(point: AnchorPoint) -> Anchor {
    let (x_offset, y_offset) = match point {
        AnchorPoint::TopLeft => (18.0, -76.0),
        AnchorPoint::BottomLeft => (178.0, 46.0),
        _ => unreachable!("test only uses left-edge anchors"),
    };
    let mut anchor = Anchor::from_relative_id(point, Some(1), point);
    anchor.x_offset = x_offset;
    anchor.y_offset = y_offset;
    anchor
}

#[test]
fn parent_cycle_does_not_recurse_until_stack_overflow() {
    let mut registry = WidgetRegistry::new();
    registry.register(make_frame(10, Some(11), 100.0, 40.0, vec![11], vec![]));
    registry.register(make_frame(11, Some(10), 200.0, 80.0, vec![10], vec![]));

    let rect = compute_frame_rect(&registry, 10, 1024.0, 768.0);

    assert_eq!(rect.width, 100.0);
    assert_eq!(rect.height, 40.0);
}

#[test]
fn anchor_cycle_does_not_recurse_until_stack_overflow() {
    let mut registry = WidgetRegistry::new();
    register_ui_parent(&mut registry);
    registry.register(make_frame(
        20,
        Some(1),
        100.0,
        40.0,
        vec![],
        vec![Anchor::from_relative_id(
            AnchorPoint::Center,
            Some(21),
            AnchorPoint::Center,
        )],
    ));
    registry.register(make_frame(
        21,
        Some(1),
        100.0,
        40.0,
        vec![],
        vec![Anchor::from_relative_id(
            AnchorPoint::Center,
            Some(20),
            AnchorPoint::Center,
        )],
    ));

    let rect = compute_frame_rect(&registry, 20, 1024.0, 768.0);

    assert_eq!(rect.width, 100.0);
    assert_eq!(rect.height, 40.0);
}

/// The root of the UI is the frame `UIParent`, not the frame with the ID 1.
#[test]
fn an_unnamed_frame_with_the_id_one_does_not_fill_the_screen() {
    for (name, size) in [(None, (30.0, 20.0)), (Some("UIParent"), (800.0, 600.0))] {
        let mut registry = WidgetRegistry::new();
        let mut frame = Frame::new(WidgetType::Frame, name.map(str::to_string), None);
        frame.id = 1;
        (frame.width, frame.height) = (30.0, 20.0);
        registry.register(frame);
        let layout =
            compute_frame_rect_cached(&registry, 1, 800.0, 600.0, &mut LayoutCache::default());
        assert_eq!((layout.rect.width, layout.rect.height), size, "{name:?}");
        assert_eq!(layout.rect_valid, name.is_some(), "{name:?}");
    }
}

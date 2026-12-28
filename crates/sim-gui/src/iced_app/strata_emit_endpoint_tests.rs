use super::{SingleStrataEmit, build_render_list, emit_single_strata};
use wow_ui_sim::render::QuadBatch;
use wow_ui_sim::widget::{AnchorPoint, Frame, LineAnchor, WidgetRegistry, WidgetType};

#[test]
fn render_list_keeps_line_with_endpoint_geometry_under_unanchored_edge_frame() {
    let (mut registry, edge_id, start_id, end_id) = edge_fixture();

    let line_id = register_endpoint_line(&mut registry, edge_id, start_id, end_id);
    let render_list = build_render_list(&[line_id], &registry, (1024.0, 768.0));

    assert_eq!(render_list.len(), 1);
    assert_eq!(render_list[0].0, line_id);
    assert!(
        render_list[0].1.width > 0.0 && render_list[0].1.height > 0.0,
        "line render rect should be derived from endpoints"
    );
    assert_line_emits_quad(&registry, line_id);
}

#[test]
fn render_list_keeps_child_anchored_to_non_parent_under_unanchored_edge_frame() {
    let (mut registry, edge_id, _, end_id) = edge_fixture();

    let arrowhead_id = register_arrowhead(&mut registry, edge_id, end_id);
    let render_list = build_render_list(&[arrowhead_id], &registry, (1024.0, 768.0));

    assert_eq!(render_list.len(), 1);
    assert_eq!(render_list[0].0, arrowhead_id);
}

/// A frame on the root under the parent without a point, and a texture that fills it.
#[test]
fn render_list_keeps_texture_that_fills_a_placed_frame_under_an_unplaced_parent() {
    let mut registry = WidgetRegistry::new();
    let root_id = register_root(&mut registry);
    let unplaced_id = register_unanchored_edge_parent(&mut registry, root_id);
    let frame_id = register_filling(&mut registry, WidgetType::Frame, unplaced_id, Some(root_id));
    let to_frame = register_filling(&mut registry, WidgetType::Texture, frame_id, Some(frame_id));
    let to_parent = register_filling(&mut registry, WidgetType::Texture, frame_id, None);

    assert_eq!(
        drawn_ids(&registry, &[to_frame, to_parent]),
        [to_frame, to_parent]
    );
}

#[test]
fn render_list_skips_regions_whose_anchors_end_at_an_unplaced_parent() {
    let mut registry = WidgetRegistry::new();
    let root_id = register_root(&mut registry);
    let unplaced_id = register_unanchored_edge_parent(&mut registry, root_id);
    let filling = register_filling(&mut registry, WidgetType::Texture, unplaced_id, None);
    let sibling = register_filling(
        &mut registry,
        WidgetType::Texture,
        unplaced_id,
        Some(filling),
    );

    assert_eq!(drawn_ids(&registry, &[filling, sibling]), [0; 0]);
}

#[test]
fn render_list_skips_regions_anchored_only_to_each_other() {
    let mut registry = WidgetRegistry::new();
    let root_id = register_root(&mut registry);
    let unplaced_id = register_unanchored_edge_parent(&mut registry, root_id);
    let first = register_filling(&mut registry, WidgetType::Texture, unplaced_id, None);
    let second = register_filling(&mut registry, WidgetType::Texture, unplaced_id, Some(first));
    for anchor in &mut registry.get_mut(first).unwrap().anchors {
        anchor.relative_to_id = Some(second as usize);
    }

    assert_eq!(drawn_ids(&registry, &[first, second]), [0; 0]);
}

#[test]
fn render_list_keeps_a_line_only_between_placed_targets() {
    let mut registry = WidgetRegistry::new();
    let root_id = register_root(&mut registry);
    let unplaced_id = register_unanchored_edge_parent(&mut registry, root_id);
    let frame_id = register_filling(&mut registry, WidgetType::Frame, unplaced_id, Some(root_id));
    let first = register_filling(&mut registry, WidgetType::Texture, frame_id, None);
    let second = register_filling(&mut registry, WidgetType::Texture, frame_id, None);
    let unplaced = register_filling(&mut registry, WidgetType::Texture, unplaced_id, None);
    let line = register_endpoint_line(&mut registry, unplaced_id, first, second);
    let broken_line = register_endpoint_line(&mut registry, unplaced_id, first, unplaced);

    assert_eq!(drawn_ids(&registry, &[line, broken_line]), [line]);
}

/// Each level has two anchors: with a walk of each path this has 2^40 steps.
#[test]
fn render_list_asks_each_target_of_a_deep_chain_once() {
    let mut registry = WidgetRegistry::new();
    let root_id = register_root(&mut registry);
    let unplaced_id = register_unanchored_edge_parent(&mut registry, root_id);
    let mut last = register_filling(&mut registry, WidgetType::Frame, unplaced_id, Some(root_id));
    for _ in 0..40 {
        last = register_filling(&mut registry, WidgetType::Frame, last, None);
    }

    assert_eq!(drawn_ids(&registry, &[last]), [last]);
}

fn drawn_ids(registry: &WidgetRegistry, bucket: &[u64]) -> Vec<u64> {
    let list = build_render_list(bucket, registry, (1024.0, 768.0));
    list.iter().map(|entry| entry.0).collect()
}

/// A child of `parent_id` with the two anchors of `SetAllPoints(target)`.
fn register_filling(
    registry: &mut WidgetRegistry,
    kind: WidgetType,
    parent_id: u64,
    target: Option<u64>,
) -> u64 {
    let mut region = Frame::new(kind, None, Some(parent_id));
    for point in [AnchorPoint::TopLeft, AnchorPoint::BottomRight] {
        region.set_point(point, target.map(|id| id as usize), point, 0.0, 0.0);
    }
    let id = region.id;
    registry.register(region);
    registry.add_child(parent_id, id);
    id
}

fn edge_fixture() -> (WidgetRegistry, u64, u64, u64) {
    let mut registry = WidgetRegistry::new();
    let root_id = register_root(&mut registry);
    let edge_id = register_unanchored_edge_parent(&mut registry, root_id);
    let start_id = register_endpoint_button(&mut registry, root_id, "Start", 100.0, 100.0);
    let end_id = register_endpoint_button(&mut registry, root_id, "End", 200.0, 140.0);
    (registry, edge_id, start_id, end_id)
}

fn register_endpoint_line(
    registry: &mut WidgetRegistry,
    edge_id: u64,
    start_id: u64,
    end_id: u64,
) -> u64 {
    let mut line = Frame::new(WidgetType::Line, None, Some(edge_id));
    line.line_start = Some(line_anchor(start_id));
    line.line_end = Some(line_anchor(end_id));
    let line_id = line.id;
    registry.register(line);
    registry.add_child(edge_id, line_id);
    line_id
}

fn line_anchor(target_id: u64) -> LineAnchor {
    LineAnchor {
        point: AnchorPoint::Center,
        target_id: Some(target_id),
        x_offset: 0.0,
        y_offset: 0.0,
    }
}

fn register_arrowhead(registry: &mut WidgetRegistry, edge_id: u64, end_id: u64) -> u64 {
    let mut arrowhead = Frame::new(WidgetType::Texture, None, Some(edge_id));
    arrowhead.set_size(16.0, 16.0);
    arrowhead.set_point(
        AnchorPoint::Center,
        Some(end_id as usize),
        AnchorPoint::Center,
        0.0,
        0.0,
    );
    let arrowhead_id = arrowhead.id;
    registry.register(arrowhead);
    registry.add_child(edge_id, arrowhead_id);
    arrowhead_id
}

fn assert_line_emits_quad(registry: &WidgetRegistry, line_id: u64) {
    let mut batch = QuadBatch::new();
    let mut text_ctx = None;
    let visible_ids = None;
    emit_single_strata(
        &mut batch,
        &mut text_ctx,
        SingleStrataEmit {
            bucket: &[line_id],
            registry,
            visible_ids: &visible_ids,
            screen_size: (1024.0, 768.0),
            pressed_frame: None,
            hovered_frame: None,
            message_frames: None,
            tooltip_data: None,
            quest_blobs: None,
            elapsed_secs: 0.0,
        },
    );

    assert_eq!(batch.vertices.len(), 4);
    assert_eq!(batch.indices.len(), 6);
}

fn register_root(registry: &mut WidgetRegistry) -> u64 {
    let mut root = Frame::new(WidgetType::Frame, Some("UIParent".to_string()), None);
    root.layout_rect = Some(wow_ui_sim::LayoutRect {
        x: 0.0,
        y: 0.0,
        width: 1024.0,
        height: 768.0,
    });
    let root_id = root.id;
    registry.register(root);
    root_id
}

fn register_unanchored_edge_parent(registry: &mut WidgetRegistry, root_id: u64) -> u64 {
    let edge = Frame::new(WidgetType::Frame, None, Some(root_id));
    let edge_id = edge.id;
    registry.register(edge);
    registry.add_child(root_id, edge_id);
    edge_id
}

fn register_endpoint_button(
    registry: &mut WidgetRegistry,
    root_id: u64,
    name: &str,
    x: f32,
    y: f32,
) -> u64 {
    let mut button = Frame::new(WidgetType::Button, Some(name.to_string()), Some(root_id));
    button.layout_rect = Some(wow_ui_sim::LayoutRect {
        x,
        y,
        width: 40.0,
        height: 40.0,
    });
    button.set_point(
        AnchorPoint::TopLeft,
        Some(root_id as usize),
        AnchorPoint::TopLeft,
        x,
        -y,
    );
    let button_id = button.id;
    registry.register(button);
    registry.add_child(root_id, button_id);
    button_id
}

#[test]
fn test_hit_rect_insets_shrinks_hittable_rect() {
    use crate::iced_app::build_hittable_rects;
    use crate::iced_app::frame_collect::CollectedFrames;
    use wow_ui_sim::LayoutRect;
    use wow_ui_sim::render::texture::UI_SCALE;
    use wow_ui_sim::widget::{Frame, WidgetRegistry};

    let mut registry = WidgetRegistry::new();
    let frame = Frame::default();
    let id = frame.id;
    registry.register(frame);
    let frame = registry.get_mut(id).unwrap();
    frame.hit_rect_insets = (10.0, 20.0, 5.0, 15.0);

    let collected = CollectedFrames {
        hittable: vec![(
            id,
            0,
            LayoutRect {
                x: 100.0,
                y: 50.0,
                width: 200.0,
                height: 100.0,
            },
        )],
    };

    let result = build_hittable_rects(&collected, &registry);
    assert_eq!(result.len(), 1);
    let (rid, rect, _key) = &result[0];
    assert_eq!(*rid, id);

    let scale = UI_SCALE;
    let expected_x = (100.0 + 10.0) * scale;
    let expected_y = (50.0 + 5.0) * scale;
    let expected_w = (200.0 - 10.0 - 20.0) * scale;
    let expected_h = (100.0 - 5.0 - 15.0) * scale;
    assert!(
        (rect.x - expected_x).abs() < 0.01,
        "x: {} != {}",
        rect.x,
        expected_x
    );
    assert!(
        (rect.y - expected_y).abs() < 0.01,
        "y: {} != {}",
        rect.y,
        expected_y
    );
    assert!(
        (rect.width - expected_w).abs() < 0.01,
        "w: {} != {}",
        rect.width,
        expected_w
    );
    assert!(
        (rect.height - expected_h).abs() < 0.01,
        "h: {} != {}",
        rect.height,
        expected_h
    );
}

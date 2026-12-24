//! Lines under a scaled parent and a clipping parent (issue #90).
#![cfg(feature = "gui")]

use super::render::{DirtyStrataRebuildParams, rebuild_dirty_strata_batches_for_registry};
use super::{RegistryQuadBatchParams, build_quad_batch_for_registry};
use rustc_hash::FxHashSet;
use std::collections::HashMap;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::{QuadBatch, QuadVertex};

const SCREEN: (f32, f32) = (800.0, 600.0);
/// The `LineRoot` rectangle: left, top, right, bottom.
const ROOT: [f32; 4] = [100.0, 100.0, 400.0, 300.0];

fn env(script: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(SCREEN.0, SCREEN.1);
    env.exec(
        r#"
        LineRoot = CreateFrame("Frame", "LineRoot", UIParent)
        LineRoot:SetSize(300, 200)
        LineRoot:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
        function MakeLine(parent, target, thickness, x1, y1, x2, y2, name)
            local line = parent:CreateLine(name, "ARTWORK")
            line:SetColorTexture(1, 0, 0, 1)
            line:SetThickness(thickness)
            line:SetStartPoint("TOPLEFT", target, x1, y1)
            line:SetEndPoint("TOPLEFT", target, x2, y2)
            return line
        end
        function MakeScaled(scale)
            local frame = CreateFrame("Frame", nil, LineRoot)
            frame:SetScale(scale)
            frame:SetSize(10, 10)
            frame:SetPoint("TOPLEFT")
            return frame
        end
        "#,
    )
    .unwrap();
    env.exec(script).unwrap();
    env
}

fn buckets(env: &WowLuaEnv) -> Vec<Vec<u64>> {
    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
    state.get_strata_buckets().unwrap().clone()
}

fn draw(env: &WowLuaEnv) -> QuadBatch {
    let buckets = buckets(env);
    let state = env.state().borrow();
    build_quad_batch_for_registry(
        RegistryQuadBatchParams::new(&state.widgets, SCREEN, &buckets).root_name(Some("LineRoot")),
    )
}

/// The red triangles the batch draws. Clipping leaves its source vertices
/// behind without an index, so only indexed vertices count.
fn red_triangles(batch: &QuadBatch) -> Vec<[QuadVertex; 3]> {
    let (triangles, _) = batch.indices.as_chunks::<3>();
    triangles
        .iter()
        .map(|triangle| triangle.map(|index| batch.vertices[index as usize]))
        .filter(|triangle| triangle.iter().all(|v| v.color == [1.0, 0.0, 0.0, 1.0]))
        .collect()
}

fn bounds(triangles: &[[QuadVertex; 3]]) -> [f32; 4] {
    assert!(!triangles.is_empty(), "the line should draw");
    let start = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    triangles.iter().flatten().fold(start, |b, vertex| {
        let [x, y] = vertex.position;
        [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]
    })
}

fn area(triangles: &[[QuadVertex; 3]]) -> f32 {
    triangles
        .iter()
        .map(|[a, b, c]| {
            let [ax, ay] = a.position;
            let ab = [b.position[0] - ax, b.position[1] - ay];
            let ac = [c.position[0] - ax, c.position[1] - ay];
            (ab[0] * ac[1] - ab[1] * ac[0]).abs() / 2.0
        })
        .sum()
}

fn assert_near(actual: &[f32], expected: &[f32], context: &str) {
    assert!(
        actual.len() == expected.len()
            && actual
                .iter()
                .zip(expected)
                .all(|(a, e)| (a - e).abs() < 0.05),
        "{context}: actual={actual:?}, expected={expected:?}"
    );
}

#[test]
fn line_offsets_and_thickness_use_the_scale_of_its_parent() {
    for scale in [1.0, 30.0, 0.5, 0.05] {
        let env = env(&format!(
            "local s = {scale}
            MakeLine(MakeScaled(s), LineRoot, 4 / s, 20 / s, -50 / s, 120 / s, -50 / s)"
        ));
        assert_near(
            &bounds(&red_triangles(&draw(&env))),
            &[120.0, 148.0, 220.0, 152.0],
            &format!("scale {scale}"),
        );
    }
}

/// As with SetPoint, the offsets belong to the region being placed, not to its target.
#[test]
fn line_offsets_ignore_the_scale_of_their_target() {
    let env = env("local target = MakeScaled(0.5)
        target:SetSize(100, 100)
        MakeLine(MakeScaled(2), target, 4, 10, -20, 60, -20)");
    assert_near(
        &bounds(&red_triangles(&draw(&env))),
        &[120.0, 136.0, 220.0, 144.0],
        "line at scale 2, target at scale 0.5",
    );
}

#[test]
fn line_layout_rect_matches_the_drawn_line() {
    for scale in [1.0, 2.0, 0.5] {
        let env = env(&format!(
            "MakeLine(MakeScaled({scale}), LineRoot, 4, 20, -50, 120, -50, 'TestLine')"
        ));
        let drawn = bounds(&red_triangles(&draw(&env)));
        let state = env.state().borrow();
        let id = state.widgets.get_id_by_name("TestLine").unwrap();
        let rect = state.widgets.get(id).unwrap().layout_rect.unwrap();
        let context = format!("scale {scale}");
        assert_near(
            &[rect.x, rect.y, rect.x + rect.width, rect.y + rect.height],
            &drawn,
            &context,
        );
        let size = [rect.width / scale, rect.height / scale];
        assert_near(&size, &[100.0, 4.0], &context);
    }
}

/// A 45 degree line, half of it below the clipping parent.
const CROSSING: &str = "MakeLine(LineRoot, LineRoot, 4, 50, -150, 150, -250)";

#[test]
fn clipping_parent_cuts_a_line_at_its_edge() {
    let whole = red_triangles(&draw(&env(CROSSING)));
    assert!(bounds(&whole)[3] > 340.0, "unclipped line passes the edge");

    let env = env(&format!("LineRoot:SetClipsChildren(true) {CROSSING}"));
    let cut = red_triangles(&draw(&env));
    let [_, _, right, bottom] = bounds(&cut);
    assert_near(&[bottom], &[ROOT[3]], "bottom edge");
    assert!(right < 204.0, "nothing past the crossing point: {right}");
    let ratio = area(&cut) / area(&whole);
    assert!((ratio - 0.5).abs() < 0.001, "half remains: {ratio}");
}

#[test]
fn clipping_parent_cuts_lines_of_scaled_children() {
    for scale in [30.0, 0.05] {
        let env = env(&format!(
            "local s = {scale}
            LineRoot:SetClipsChildren(true)
            MakeLine(MakeScaled(s), LineRoot, 4 / s, 50 / s, -150 / s, 150 / s, -250 / s)"
        ));
        let [left, _, right, bottom] = bounds(&red_triangles(&draw(&env)));
        assert!(
            left > 145.0 && right < 204.0,
            "scale {scale}: {left}..{right}"
        );
        assert_near(&[bottom], &[ROOT[3]], &format!("scale {scale}"));
    }
}

#[test]
fn clipping_parent_keeps_the_near_side_of_a_thick_line() {
    // Its centre is 5 below the parent's bottom edge, and it is 20 thick.
    let env = env("LineRoot:SetClipsChildren(true)
        MakeLine(LineRoot, LineRoot, 20, 50, -205, 150, -205)");
    assert_near(
        &bounds(&red_triangles(&draw(&env))),
        &[150.0, 295.0, 250.0, 300.0],
        "visible strip",
    );
}

#[test]
fn clipping_parent_hides_a_line_outside_it() {
    let env = env("LineRoot:SetClipsChildren(true)
        MakeLine(LineRoot, LineRoot, 4, 50, -250, 150, -350)");
    assert!(red_triangles(&draw(&env)).is_empty());
}

#[test]
fn clipped_textured_line_keeps_its_texture_and_mapping() {
    let env = env("LineRoot:SetClipsChildren(true)
        local line = MakeLine(LineRoot, LineRoot, 4, 50, -150, 50, -250)
        line:SetTexture('Interface/AddOns/LineTest/line')
        line:SetVertexColor(1, 0, 0, 1)");
    let batch = draw(&env);
    let triangles = red_triangles(&batch);
    assert_near(
        &bounds(&triangles),
        &[148.0, 250.0, 152.0, 300.0],
        "cut line",
    );
    for vertex in triangles.iter().flatten() {
        assert_eq!(vertex.tex_index, -2, "still waits for its texture");
        // U runs along the line, which is 100 long.
        let along = (vertex.position[1] - 250.0) / 100.0;
        assert_near(&[vertex.tex_coords[0]], &[along], "texture stays in place");
    }
    let requested = |index: u32| {
        batch.texture_requests.iter().any(|request| {
            request.path.to_lowercase().contains("linetest")
                && (request.vertex_start..request.vertex_start + request.vertex_count)
                    .contains(&index)
        })
    };
    let unrequested = batch
        .indices
        .iter()
        .filter(|&&index| batch.vertices[index as usize].color == [1.0, 0.0, 0.0, 1.0])
        .filter(|&&index| !requested(index))
        .count();
    assert_eq!(unrequested, 0, "every drawn vertex has a texture request");
}

/// The window reuses each clean frame's quads when another frame changes.
#[test]
fn incremental_rebuild_keeps_lines_clipped() {
    let env = env(&format!("LineRoot:SetClipsChildren(true) {CROSSING}"));
    let buckets = buckets(&env);
    let state = env.state().borrow();
    let mut batches = std::array::from_fn(|_| None);
    let mut snapshots = std::array::from_fn(|_| None);
    let clean = FxHashSet::default();
    let areas = [None, Some(&clean)].map(|dirty_ids| {
        rebuild_dirty_strata_batches_for_registry(
            &mut batches,
            &mut snapshots,
            &mut None,
            DirtyStrataRebuildParams {
                dirty: u16::MAX,
                dirty_ids,
                size: iced::Size::new(SCREEN.0, SCREEN.1),
                strata_buckets: &buckets,
                widgets: &state.widgets,
                pressed_frame: None,
                hovered_frame: None,
                message_frames: &HashMap::new(),
                tooltip_data: &HashMap::new(),
                quest_blobs: &HashMap::new(),
                elapsed_secs: 0.0,
            },
        );
        let triangles: Vec<_> = batches
            .iter()
            .flatten()
            .flat_map(|batch| red_triangles(batch))
            .collect();
        assert_near(&[bounds(&triangles)[3]], &[ROOT[3]], "bottom edge");
        area(&triangles)
    });
    assert_eq!(areas[0], areas[1], "fresh and reused quads are the same");
}

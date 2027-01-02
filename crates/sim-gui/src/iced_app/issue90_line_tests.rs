//! Line regions follow their frame's scale, `SetClipsChildren` and the Line
//! animations (issue #90).
#![cfg(feature = "gui")]

use super::render::{DirtyStrataRebuildParams, rebuild_dirty_strata_batches_for_registry};
use super::{RegistryQuadBatchParams, build_quad_batch_for_registry};
use crate::render::{QuadBatch, QuadVertex};
use std::collections::HashMap;
use wow_ui_sim::LayoutRect;
use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

const SCREEN: (f32, f32) = (1024.0, 768.0);

/// Corner offset across the stroke of a (120, 220) line of thickness 4.
const PERP: (f32, f32) = (-1.755_79, 0.957_70);

/// The report's example without its clip: three equal lines at three scales.
/// The clip frame is 600x200 at the screen center, its TOPLEFT at (212, 284).
const THREE_SCALES: &str = r#"
    local root = CreateFrame("Frame", "Issue90Root", UIParent)
    root:SetAllPoints(UIParent)
    local clip = CreateFrame("Frame", "Issue90Clip", root)
    clip:SetSize(600, 200)
    clip:SetPoint("CENTER")
    for i, scale in ipairs({ 1, 30, 0.05 }) do
        local child = CreateFrame("Frame", nil, clip)
        child:SetScale(scale)
        child:SetSize(10, 10)
        child:SetPoint("TOPLEFT")
        local line = child:CreateLine("Issue90Line" .. i, "ARTWORK")
        line:SetColorTexture(i * 0.25, 0.6, 1, 1)
        line:SetThickness(4 / scale)
        line:SetStartPoint("TOPLEFT", child, i * 160 / scale, -40 / scale)
        line:SetEndPoint("TOPLEFT", child, (i * 160 + 120) / scale, -260 / scale)
    end
"#;

pub(super) fn env_with(lua: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(SCREEN.0, SCREEN.1);
    env.exec(lua).unwrap();
    env
}

fn build_batch(env: &WowLuaEnv) -> QuadBatch {
    build_batch_of(env, "Issue90Root")
}

pub(super) fn build_batch_of(env: &WowLuaEnv, root: &str) -> QuadBatch {
    let buckets = {
        let mut state = env.state().borrow_mut();
        state.ensure_layout_rects();
        let _ = state.get_strata_buckets();
        state.strata_buckets.as_ref().unwrap().clone()
    };
    let state = env.state().borrow();
    build_quad_batch_for_registry(
        RegistryQuadBatchParams::new(&state.widgets, SCREEN, &buckets).root_name(Some(root)),
    )
}

/// The indexed vertices of the test line with this red value.
pub(super) fn drawn(batch: &QuadBatch, red: f32) -> Vec<QuadVertex> {
    of_red(indexed_vertices(batch), red)
}

fn of_red(mut vertices: Vec<QuadVertex>, red: f32) -> Vec<QuadVertex> {
    vertices.retain(|vertex| vertex.color == [red, 0.6, 1.0, 1.0]);
    vertices
}

fn indexed_vertices(batch: &QuadBatch) -> Vec<QuadVertex> {
    let indices = batch.indices.iter();
    indices
        .map(|&index| batch.vertices[index as usize])
        .collect()
}

/// Each call draws the next frame as the window does: all of the first one, then
/// only what is marked. It returns the batches of the whole picture.
pub(super) fn window(env: &WowLuaEnv) -> impl FnMut() -> Vec<QuadBatch> + '_ {
    let mut batches = std::array::from_fn(|_| None);
    let mut snapshots = std::array::from_fn(|_| None);
    let mut first_frame = true;
    move || {
        let buckets = {
            let mut state = env.state().borrow_mut();
            state.ensure_layout_rects();
            state.get_strata_buckets().unwrap().clone()
        };
        let state = env.state().borrow();
        let (mask, ids) = state.widgets.take_render_dirty_with_ids();
        assert!(first_frame || ids.is_some(), "an incremental rebuild");
        rebuild_dirty_strata_batches_for_registry(
            &mut batches,
            &mut snapshots,
            &mut None,
            DirtyStrataRebuildParams {
                dirty: if first_frame { u16::MAX } else { mask },
                dirty_ids: ids.as_ref().filter(|_| !first_frame),
                size: iced::Size::new(SCREEN.0, SCREEN.1),
                strata_buckets: &buckets,
                widgets: &state.widgets,
                hovered_frame: None,
                message_frames: &HashMap::new(),
                tooltip_data: &HashMap::new(),
                quest_blobs: &HashMap::new(),
                unit_pins: &HashMap::new(),
                elapsed_secs: 0.0,
            },
        );
        first_frame = false;
        batches
            .iter()
            .flatten()
            .map(|batch| QuadBatch::clone(batch))
            .collect()
    }
}

pub(super) fn vertices_of(picture: &[QuadBatch]) -> Vec<QuadVertex> {
    picture.iter().flat_map(indexed_vertices).collect()
}

/// `[min x, min y, max x, max y]` of the drawn vertices.
pub(super) fn bounds(vertices: &[QuadVertex]) -> [f32; 4] {
    let empty = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    vertices.iter().fold(empty, |edges, vertex| {
        let [x, y] = vertex.position;
        [
            edges[0].min(x),
            edges[1].min(y),
            edges[2].max(x),
            edges[3].max(y),
        ]
    })
}

pub(super) fn assert_close(actual: &[f32], expected: &[f32]) {
    let close = actual.len() == expected.len()
        && actual
            .iter()
            .zip(expected)
            .all(|(a, e)| (a - e).abs() < 0.01);
    assert!(close, "{actual:?} != {expected:?}");
}

pub(super) fn layout_rect(env: &WowLuaEnv, name: &str) -> LayoutRect {
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name(name).unwrap();
    wow_ui_sim::layout::compute_frame_rect(&state.widgets, id, SCREEN.0, SCREEN.1)
}

#[test]
fn issue90_scaled_lines_have_equal_screen_geometry() {
    let env = env_with(THREE_SCALES);
    let batch = build_batch(&env);
    for (index, red) in [0.25, 0.5, 0.75].into_iter().enumerate() {
        let start = 212.0 + 160.0 * (index + 1) as f32;
        let edges = [
            start + PERP.0,
            324.0 - PERP.1,
            start + 120.0 - PERP.0,
            544.0 + PERP.1,
        ];
        assert_close(&bounds(&drawn(&batch, red)), &edges);

        // The layout rect feeds GetRect, hit tests and the dump: the bounds of
        // the two ends, without the thickness (VERIFIED, clean-room 152).
        let rect = layout_rect(&env, &format!("Issue90Line{}", index + 1));
        assert_close(
            &[rect.x, rect.y, rect.width, rect.height],
            &[start, 324.0, 120.0, 220.0],
        );
    }
}

#[test]
fn issue90_unscaled_unclipped_line_is_one_plain_quad() {
    let env = env_with(THREE_SCALES);
    let batch = build_batch(&env);
    let vertices = drawn(&batch, 0.25);
    let positions: Vec<f32> = vertices.iter().flat_map(|v| v.position).collect();
    let (start, end) = ((372.0, 324.0), (492.0, 544.0));
    let plus = |p: (f32, f32)| [p.0 + PERP.0, p.1 + PERP.1];
    let minus = |p: (f32, f32)| [p.0 - PERP.0, p.1 - PERP.1];
    let corners = [
        plus(start),
        minus(start),
        minus(end),
        plus(start),
        minus(end),
        plus(end),
    ];
    assert_close(&positions, corners.as_flattened());
    let uvs: Vec<[f32; 2]> = vertices.iter().map(|v| v.tex_coords).collect();
    let (top_left, bottom_right) = ([0.0, 0.0], [1.0, 1.0]);
    let expected = [
        top_left,
        [0.0, 1.0],
        bottom_right,
        top_left,
        bottom_right,
        [1.0, 0.0],
    ];
    assert_eq!(uvs, expected);
}

/// The parent's scale moves the offsets; the scale of the target (3) does not.
#[test]
fn issue90_line_follows_a_later_scale_of_its_parent() {
    let env = env_with(
        r#"
        local root = CreateFrame("Frame", "Issue90Root", UIParent)
        root:SetAllPoints(UIParent)
        local holder = CreateFrame("Frame", "Issue90Holder", root)
        holder:SetSize(10, 10)
        holder:SetPoint("TOPLEFT")
        local target = CreateFrame("Frame", nil, root)
        target:SetScale(3)
        target:SetSize(10, 10)
        target:SetPoint("TOPLEFT", 100 / 3, -100 / 3)
        local line = holder:CreateLine(nil, "ARTWORK")
        line:SetColorTexture(0.25, 0.6, 1, 1)
        line:SetThickness(4)
        line:SetStartPoint("BOTTOMRIGHT", target, 10, -10)
        line:SetEndPoint("BOTTOMRIGHT", target, 110, -10)
        "#,
    );
    let before = bounds(&drawn(&build_batch(&env), 0.25));
    assert_close(&before, &[140.0, 138.0, 240.0, 142.0]);

    env.exec("Issue90Holder:SetScale(2)").unwrap();
    let after = bounds(&drawn(&build_batch(&env), 0.25));
    assert_close(&after, &[150.0, 146.0, 350.0, 154.0]);
}

/// A parent with scale 0.5 and a target with scale 3, whose screen rect is
/// (100, 100, 30, 30). The first line has its own scale 2.
const LINE_SCALE_IN_SCALED_PARENT: &str = r#"
    local root = CreateFrame("Frame", "Issue90Root", UIParent)
    root:SetAllPoints(UIParent)
    local holder = CreateFrame("Frame", nil, root)
    holder:SetScale(0.5)
    holder:SetSize(10, 10)
    holder:SetPoint("TOPLEFT")
    local target = CreateFrame("Frame", nil, root)
    target:SetScale(3)
    target:SetSize(10, 10)
    target:SetPoint("TOPLEFT", 100 / 3, -100 / 3)
    local function draw(name, red, thickness, y)
        local line = holder:CreateLine(name, "ARTWORK")
        line:SetColorTexture(red, 0.6, 1, 1)
        line:SetThickness(thickness)
        line:SetStartPoint("BOTTOMRIGHT", target, 20, y)
        line:SetEndPoint("BOTTOMRIGHT", target, 220, y)
        return line
    end
    draw("Issue90Scaled", 0.25, 4, -20):SetScale(2)
    draw("Issue90Thin", 0.5, 0.5, -60)
"#;

/// VERIFIED (clean-room 126): offsets x 0.5 (parent), thickness x 1 (line).
#[test]
fn issue90_offsets_skip_the_own_scale_of_the_line() {
    let env = env_with(LINE_SCALE_IN_SCALED_PARENT);
    let drawn_bounds = bounds(&drawn(&build_batch(&env), 0.25));
    assert_close(&drawn_bounds, &[140.0, 138.0, 240.0, 142.0]);
    let rect = layout_rect(&env, "Issue90Scaled");
    assert_close(
        &[rect.x, rect.y, rect.width, rect.height],
        &[140.0, 140.0, 100.0, 0.0],
    );
}

/// VERIFIED (clean-room 126): no minimum of one pixel; 0.5 x 0.5 is 0.25.
#[test]
fn issue90_thin_line_is_not_raised_to_one_pixel() {
    let env = env_with(LINE_SCALE_IN_SCALED_PARENT);
    let drawn_bounds = bounds(&drawn(&build_batch(&env), 0.5));
    assert_close(&drawn_bounds, &[140.0, 159.875, 240.0, 160.125]);
}

/// Each line of the report's example is cut where its edges cross the clip
/// bottom at y = 484, and its texture coordinates are cut with it.
#[test]
fn issue90_diagonal_lines_are_cut_at_the_clip_edge() {
    let env = env_with(THREE_SCALES);
    env.exec("Issue90Clip:SetClipsChildren(true)").unwrap();
    let batch = build_batch(&env);
    for (index, red) in [0.25, 0.5, 0.75].into_iter().enumerate() {
        let start = 212.0 + 160.0 * (index + 1) as f32;
        let vertices = drawn(&batch, red);
        let edges = [start + PERP.0, 324.0 - PERP.1, start + 89.551, 484.0];
        assert_close(&bounds(&vertices), &edges);
        let max_u = vertices.iter().map(|v| v.tex_coords[0]).fold(0.0, f32::max);
        assert_close(&[max_u], &[0.7316]);
    }
}

/// The clip frame is 600x200 with its TOPLEFT at (212, 284).
#[test]
fn issue90_clip_cuts_by_the_stroke_not_by_the_endpoints() {
    let env = env_with(
        r#"
        local root = CreateFrame("Frame", "Issue90Root", UIParent)
        root:SetAllPoints(UIParent)
        local clip = CreateFrame("Frame", nil, root)
        clip:SetSize(600, 200)
        clip:SetPoint("CENTER")
        clip:SetClipsChildren(true)
        local function draw(red, thickness, x1, y1, x2, y2)
            local line = clip:CreateLine(nil, "ARTWORK")
            line:SetColorTexture(red, 0.6, 1, 1)
            line:SetThickness(thickness)
            line:SetStartPoint("TOPLEFT", clip, x1, y1)
            line:SetEndPoint("TOPLEFT", clip, x2, y2)
        end
        draw(0.25, 4, 20, -260, 300, -300)
        draw(0.5, 40, 40, -210, 200, -210)
        "#,
    );
    let batch = build_batch(&env);
    assert!(drawn(&batch, 0.25).is_empty(), "line below the clip");
    // Both ends are below the clip; the upper half of the stroke reaches in.
    assert_close(&bounds(&drawn(&batch, 0.5)), &[252.0, 474.0, 412.0, 484.0]);
}

/// One vertical line, 2 thick, in a clip whose bottom is at y = 300. Its ends
/// are at x = 150, from y = 350 up to `top`.
fn draw_below_clip(texture: &str, top: f32) -> QuadBatch {
    let env = env_with(&format!(
        r#"
        local root = CreateFrame("Frame", "Issue90Root", UIParent)
        root:SetAllPoints(UIParent)
        local clip = CreateFrame("Frame", nil, root)
        clip:SetSize(200, 200)
        clip:SetPoint("TOPLEFT", root, "TOPLEFT", 100, -100)
        clip:SetClipsChildren(true)
        local line = clip:CreateLine(nil, "ARTWORK")
        line:{texture}
        line:SetThickness(2)
        line:SetStartPoint("TOPLEFT", clip, 50, -250)
        line:SetEndPoint("TOPLEFT", clip, 50, {end_y})
        "#,
        end_y = 100.0 - top,
    ));
    build_batch(&env)
}

/// The scene background also asks for textures; its tile edges are not at x = 150.
fn is_on_test_line(vertex: &QuadVertex) -> bool {
    (148.0..=152.0).contains(&vertex.position[0])
}

/// The textures the line asks for. The clip cuts a stroke in pieces, and each piece repeats
/// the request.
fn line_textures(batch: &QuadBatch) -> std::collections::HashSet<&str> {
    batch
        .texture_requests
        .iter()
        .filter(|r| is_on_test_line(&batch.vertices[r.vertex_start as usize]))
        .map(|r| r.path.as_str())
        .collect()
}

#[test]
fn issue90_line_outside_the_clip_asks_for_no_texture() {
    let batch = draw_below_clip("SetTexture('Interface/AddOns/Issue90/line')", 320.0);
    assert!(line_textures(&batch).is_empty());
}

/// The end cap of a talent arrow reaches 2.5 past the end at y = 301.2, so the
/// line is drawn although both ends are below the clip. Mists, Era and Anniversary
/// have no talent arrow atlas.
#[cfg(not(classic_client_api))]
#[test]
fn issue90_arrow_cap_keeps_a_line_that_reaches_the_clip() {
    let batch = draw_below_clip("SetAtlas('talents-arrow-line-gray')", 301.2);
    assert_eq!(line_textures(&batch).len(), 1);
    let cap: Vec<QuadVertex> = batch
        .indices
        .iter()
        .map(|&index| batch.vertices[index as usize])
        .filter(|vertex| vertex.tex_index == -2 && is_on_test_line(vertex))
        .collect();
    assert_close(&bounds(&cap), &[149.0, 298.7, 151.0, 300.0]);
}

/// The owner TOPLEFT is at (100, 100). The line runs from (120, 150) to
/// (320, 150) and is 10 thick.
const ANIMATED_LINE: &str = r#"
    local root = CreateFrame("Frame", "Issue90Root", UIParent)
    root:SetAllPoints(UIParent)
    Owner = CreateFrame("Frame", "Issue90Owner", root)
    Owner:SetSize(400, 200)
    Owner:SetPoint("TOPLEFT", root, "TOPLEFT", 100, -100)
    local line = Owner:CreateLine("Issue90Fill", "ARTWORK")
    line:SetColorTexture(0.25, 0.6, 1, 1)
    line:SetThickness(10)
    line:SetStartPoint("TOPLEFT", Owner, 20, -50)
    line:SetEndPoint("TOPLEFT", Owner, 220, -50)
    Owner.Fill = line
    Group = Owner:CreateAnimationGroup()
"#;

const AS_SET: [f32; 4] = [120.0, 145.0, 320.0, 155.0];

fn line_bounds(env: &WowLuaEnv) -> [f32; 4] {
    bounds(&drawn(&build_batch(env), 0.25))
}

/// Length factor 0.2 to 1 and thickness factor 1 to 3 over 2 s.
fn line_scale_env(origin: &str) -> WowLuaEnv {
    let env = env_with(ANIMATED_LINE);
    env.exec(&format!(
        r#"
        local scale = Group:CreateAnimation("LineScale")
        scale:SetChildKey("Fill")
        scale:SetScaleFrom(0.2, 1)
        scale:SetScaleTo(1, 3)
        scale:SetOrigin("{origin}", 0, 0)
        scale:SetDuration(2)
        Group:Play()
        "#
    ))
    .unwrap();
    env
}

/// INFERRED: x scales the length about the origin point, y the thickness.
#[test]
fn issue90_line_scale_changes_the_line_about_its_origin() {
    for (origin, halfway) in [
        ("LEFT", [120.0, 140.0, 240.0, 160.0]),
        ("CENTER", [160.0, 140.0, 280.0, 160.0]),
        ("RIGHT", [200.0, 140.0, 320.0, 160.0]),
    ] {
        let env = line_scale_env(origin);
        let rect = layout_rect(&env, "Issue90Fill");
        env.fire_on_update(1.0).unwrap();
        assert_close(&line_bounds(&env), &halfway);
        assert_eq!(layout_rect(&env, "Issue90Fill"), rect, "{origin}");
        env.fire_on_update(1.5).unwrap();
        assert_close(&line_bounds(&env), &AS_SET);
    }
}

/// VERIFIED (clean-room 132): positive y moves a horizontal line down.
#[test]
fn issue90_line_translation_moves_both_ends_until_stop() {
    let env = env_with(ANIMATED_LINE);
    env.exec(
        r#"
        local move = Group:CreateAnimation("LineTranslation")
        move:SetChildKey("Fill")
        move:SetOffset(30, 20)
        move:SetDuration(2)
        Group:Play()
        "#,
    )
    .unwrap();
    assert_close(&line_bounds(&env), &AS_SET);
    env.fire_on_update(1.0).unwrap();
    assert_close(&line_bounds(&env), &[135.0, 155.0, 335.0, 165.0]);
    env.exec("Group:Stop()").unwrap();
    assert_close(&line_bounds(&env), &AS_SET);
}

#[test]
fn issue90_line_scale_of_a_later_order_waits_for_its_turn() {
    let env = env_with(ANIMATED_LINE);
    env.exec(
        r#"
        local wait = Group:CreateAnimation("Animation")
        wait:SetDuration(1)
        local scale = Group:CreateAnimation("LineScale")
        scale:SetOrder(2)
        scale:SetChildKey("Fill")
        scale:SetScaleFrom(0.2, 1)
        scale:SetScaleTo(1, 1)
        scale:SetOrigin("LEFT", 0, 0)
        scale:SetDuration(1)
        Group:Play()
        "#,
    )
    .unwrap();
    env.fire_on_update(0.5).unwrap();
    assert_close(&line_bounds(&env), &AS_SET);
    env.fire_on_update(1.0).unwrap();
    assert_close(&line_bounds(&env), &[120.0, 145.0, 240.0, 155.0]);
}

const PATH_LINE_XML: &str = r#"<Ui><Frame name="Issue90PathTemplate" virtual="true">
    <Layers><Layer level="ARTWORK"><Line parentKey="Fill" thickness="10"/></Layer></Layers>
    <Animations><AnimationGroup parentKey="Reveal" setToFinalAlpha="true">
        <LineScale childKey="Fill" duration="2" fromScaleX="0.2" fromScaleY="1" toScaleX="1" toScaleY="1">
            <Origin point="LEFT"/>
        </LineScale>
    </AnimationGroup></Animations></Frame></Ui>"#;

/// The XML shape of the flight map's path line.
#[test]
fn issue90_line_scale_from_xml_grows_from_the_start_point() {
    let env = env_with(ANIMATED_LINE);
    let addon = tempfile::tempdir().unwrap();
    let toc = addon.path().join("Issue90.toc");
    std::fs::write(&toc, "## Title: Issue90\nIssue90.xml\n").unwrap();
    std::fs::write(addon.path().join("Issue90.xml"), PATH_LINE_XML).unwrap();
    load_addon(&env.loader_env(), &toc).unwrap();
    env.exec(
        r#"
        Owner.Fill:Hide()
        local path = CreateFrame("Frame", nil, Issue90Root, "Issue90PathTemplate")
        path:SetAllPoints(Owner)
        path.Fill:SetColorTexture(0.25, 0.6, 1, 1)
        path.Fill:SetStartPoint("TOPLEFT", path, 20, -50)
        path.Fill:SetEndPoint("TOPLEFT", path, 220, -50)
        path.Reveal:Play()
        "#,
    )
    .unwrap();
    env.fire_on_update(1.0).unwrap();
    assert_close(&line_bounds(&env), &[120.0, 145.0, 240.0, 155.0]);
}

/// VERIFIED (clean-room 132): the mask works in screen space. It covers x 150
/// to 250 of the line from 120 to 320.
#[test]
fn issue90_mask_cuts_a_line() {
    let env = env_with(ANIMATED_LINE);
    env.exec(
        r#"
        local mask = Owner:CreateMaskTexture()
        mask:SetTexture("Interface\\CharacterFrame\\TempPortraitAlphaMask")
        mask:SetSize(100, 100)
        mask:SetPoint("TOPLEFT", Owner, "TOPLEFT", 50, 0)
        Owner:CreateTexture().AddMaskTexture(Owner.Fill, mask)
        "#,
    )
    .unwrap();
    let batch = build_batch(&env);
    let vertices = drawn(&batch, 0.25);
    assert_close(&bounds(&vertices), &[150.0, 145.0, 250.0, 155.0]);
    assert!(vertices.iter().all(|vertex| vertex.mask_tex_index == -2));
    assert!(!batch.mask_texture_requests.is_empty());
    // The mask coordinates follow the screen position: x 150..250, y 100..200.
    for vertex in vertices {
        let [x, y] = vertex.position;
        assert_close(
            &vertex.mask_tex_coords,
            &[(x - 150.0) / 100.0, (y - 100.0) / 100.0],
        );
    }
}

/// Start a `LineScale` to `scale` on the line and return the drawn bounds at its
/// half time.
fn half_scaled_bounds(setup: &str, scale: (f32, f32), origin: &str) -> [f32; 4] {
    let env = env_with(ANIMATED_LINE);
    env.exec(&format!(
        r#"
        {setup}
        local scale = Group:CreateAnimation("LineScale")
        scale:SetChildKey("Fill")
        scale:SetScaleFrom(1, 1)
        scale:SetScaleTo({x}, {y})
        scale:SetOrigin({origin})
        scale:SetDuration(2)
        Group:Play()
        "#,
        x = scale.0,
        y = scale.1,
    ))
    .unwrap();
    env.fire_on_update(1.0).unwrap();
    line_bounds(&env)
}

/// VERIFIED (clean-room 132): `TOPLEFT` and `BOTTOMLEFT` keep opposite edges
/// when the thickness grows, and act as `LEFT` for the length. VERIFIED (clean-room 140):
/// a factor of 0 is 0.001, so half time has 0.5005 of the length of 200.
#[test]
fn issue90_line_scale_corner_origins_keep_one_edge() {
    for (origin, expected) in [
        (r#""LEFT", 0, 0"#, [120.0, 140.0, 220.1, 160.0]),
        (r#""TOPLEFT", 0, 0"#, [120.0, 145.0, 220.1, 165.0]),
        (r#""BOTTOMLEFT", 0, 0"#, [120.0, 135.0, 220.1, 155.0]),
    ] {
        assert_close(&half_scaled_bounds("", (0.0, 3.0), origin), &expected);
    }
}

/// VERIFIED (clean-room 132): `LEFT` is the start point of a line from right to
/// left, and origin offsets follow the axes of the line.
#[test]
fn issue90_line_scale_axes_follow_the_direction_of_the_line() {
    let reversed = r#"
        Owner.Fill:SetStartPoint("TOPLEFT", Owner, 220, -50)
        Owner.Fill:SetEndPoint("TOPLEFT", Owner, 20, -50)
        "#;
    assert_close(
        &half_scaled_bounds(reversed, (0.0, 1.0), r#""LEFT", 0, 0"#),
        &[219.9, 145.0, 320.0, 155.0],
    );
    // Raw units: 1/32 is 40 along the line, so 40 to the left on the screen;
    // 1/128 is 10 toward its top edge, so 10 down.
    assert_close(
        &half_scaled_bounds(reversed, (0.0, 3.0), r#""LEFT", 0.03125, 0.0078125"#),
        &[199.92, 130.0, 300.02, 150.0],
    );
}

/// VERIFIED (clean-room 136): the top edge is on the left looking from start to
/// end, so `TOPLEFT` keeps the left edge of a line that goes up and the right
/// edge of a line that goes down.
#[test]
fn issue90_line_scale_top_side_of_vertical_lines() {
    for (ends, expected) in [
        ([-90, -50], [115.0, 150.0, 135.0, 190.0]),
        ([-50, -90], [105.0, 150.0, 125.0, 190.0]),
    ] {
        let [from, to] = ends;
        let vertical = format!(
            r#"
            Owner.Fill:SetStartPoint("TOPLEFT", Owner, 20, {from})
            Owner.Fill:SetEndPoint("TOPLEFT", Owner, 20, {to})
            "#
        );
        assert_close(
            &half_scaled_bounds(&vertical, (1.0, 3.0), r#""TOPLEFT", 0, 0"#),
            &expected,
        );
    }
}

/// Ends of the drawn stroke: the midpoints of its two short sides.
fn drawn_ends(env: &WowLuaEnv) -> [f32; 4] {
    let vertices = drawn(&build_batch(env), 0.25);
    // Indices are TL, BL, BR, TL, BR, TR of the stroke.
    let middle = |a: usize, b: usize| {
        let (a, b) = (vertices[a].position, vertices[b].position);
        [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
    };
    let [start, end] = [middle(0, 1), middle(2, 5)];
    [start[0], start[1], end[0], end[1]]
}

/// VERIFIED (clean-room 132): the line's own effective scale applies. INFERRED:
/// the slope formula, and no movement of a vertical line.
#[test]
fn issue90_line_translation_depends_on_the_slope_and_own_scale() {
    // Screen ends before the animation, and after half of (30, 40) at scale 2.
    for (ends, expected) in [
        // Slope 4/3 (y up): (15 + 4/3 * 20, 4/3 * 15 - 20) * 3/5 * 2 = (50, 0).
        ([20, -90, 50, -50], [170.0, 190.0, 200.0, 150.0]),
        // Vertical: no movement.
        ([20, -90, 20, -50], [120.0, 190.0, 120.0, 150.0]),
        // Horizontal from right to left: (30, 40) on the screen.
        ([220, -50, 20, -50], [350.0, 190.0, 150.0, 190.0]),
    ] {
        let env = env_with(ANIMATED_LINE);
        let [x1, y1, x2, y2] = ends;
        env.exec(&format!(
            r#"
            Owner.Fill:SetScale(2)
            Owner.Fill:SetStartPoint("TOPLEFT", Owner, {x1}, {y1})
            Owner.Fill:SetEndPoint("TOPLEFT", Owner, {x2}, {y2})
            local move = Group:CreateAnimation("LineTranslation")
            move:SetChildKey("Fill")
            move:SetOffset(30, 40)
            move:SetDuration(2)
            Group:Play()
            "#
        ))
        .unwrap();
        env.fire_on_update(1.0).unwrap();
        assert_close(&drawn_ends(&env), &expected);
    }
}

/// VERIFIED (clean-room 132): plain `Translation` and `Scale` act on a Line in
/// screen axes, y up; `GetRect` keeps the set line.
#[test]
fn issue90_plain_translation_and_scale_act_on_a_line() {
    let env = env_with(ANIMATED_LINE);
    env.exec(
        r#"
        local move = Group:CreateAnimation("Translation")
        move:SetChildKey("Fill")
        move:SetOffset(30, 20)
        move:SetDuration(2)
        local scale = Group:CreateAnimation("Scale")
        scale:SetChildKey("Fill")
        scale:SetScaleFrom(1, 1)
        scale:SetScaleTo(0, 5)
        scale:SetDuration(2)
        Group:Play()
        "#,
    )
    .unwrap();
    let rect = layout_rect(&env, "Issue90Fill");
    env.fire_on_update(1.0).unwrap();
    // Scale (0.5005, 3) about the centre (220, 150), then (15, 10 up).
    assert_close(&line_bounds(&env), &[184.95, 125.0, 285.05, 155.0]);
    assert_eq!(layout_rect(&env, "Issue90Fill"), rect);
    env.exec("Group:Stop()").unwrap();
    assert_close(&line_bounds(&env), &AS_SET);
}

/// VERIFIED (clean-room 132): a mask is not stretched along a diagonal line, and
/// a region takes at most three masks.
#[test]
fn issue90_diagonal_line_mask_is_in_screen_space_and_limited_to_three() {
    let env = env_with(ANIMATED_LINE);
    // The simulator has no method list of Wrath.
    #[cfg(not(feature = "client-wrath"))]
    env.exec("assert(Owner.Fill.AddMaskTexture == nil and Owner:CreateMaskTexture().AddMaskTexture == nil)")
        .unwrap();
    env.exec(
        r#"
        local texture, line = Owner:CreateTexture(), Owner.Fill
        Owner.Fill:SetStartPoint("TOPLEFT", Owner, 20, -90)
        Owner.Fill:SetEndPoint("TOPLEFT", Owner, 220, -10)
        for index = 1, 3 do
            local mask = Owner:CreateMaskTexture()
            mask:SetTexture("Interface\\CharacterFrame\\TempPortraitAlphaMask")
            mask:SetSize(100, 100)
            mask:SetPoint("TOPLEFT", Owner, "TOPLEFT", 50, 0)
            texture.AddMaskTexture(line, mask)
        end
        local extra = Owner:CreateMaskTexture()
        local ok, message = pcall(texture.AddMaskTexture, line, extra)
        assert(not ok and message:find("maximum number of mask textures (3)", 1, true), message)
        assert(texture.GetNumMaskTextures(line) == 3)
        "#,
    )
    .unwrap();
    let vertices = drawn(&build_batch(&env), 0.25);
    assert!(!vertices.is_empty());
    for vertex in vertices {
        let [x, y] = vertex.position;
        assert!((149.99..=250.01).contains(&x), "{x}");
        assert_close(
            &vertex.mask_tex_coords,
            &[(x - 150.0) / 100.0, (y - 100.0) / 100.0],
        );
    }
}

/// VERIFIED (clean-room 132): during and after the animations the getters keep
/// the set values, and after the finish the line is drawn as set.
#[test]
fn issue90_line_getters_keep_set_values_and_finish_restores() {
    let env = env_with(ANIMATED_LINE);
    env.exec(NEAR).unwrap();
    env.exec(
        r#"
        function AssertSetValues()
            local _, _, x, y = Owner.Fill:GetStartPoint()
            Near({ 20, -50, 10 }, x, y, Owner.Fill:GetThickness())
            Near({ 120, 618, 200, 0 }, Owner.Fill:GetRect())
        end
        AssertSetValues()
        local scale = Group:CreateAnimation("LineScale")
        scale:SetScaleFrom(0.2, 4)
        scale:SetScaleTo(0.5, 2)
        local move = Group:CreateAnimation("LineTranslation")
        move:SetOffset(30, 20)
        for _, animation in ipairs({ scale, move }) do
            animation:SetChildKey("Fill")
            animation:SetDuration(2)
        end
        Group:SetToFinalAlpha(true)
        Group:Play()
        "#,
    )
    .unwrap();
    env.fire_on_update(1.0).unwrap();
    env.exec("AssertSetValues()").unwrap();
    env.fire_on_update(1.5).unwrap();
    env.exec("assert(Group:IsDone()) AssertSetValues()")
        .unwrap();
    assert_close(&line_bounds(&env), &AS_SET);
}

/// `Near(expected, ...)`: the results are these numbers, no more and no fewer.
const NEAR: &str = r##"
    function Near(expected, ...)
        local count = select("#", ...)
        assert(count == #expected, "result count " .. count)
        for i, value in ipairs(expected) do
            local actual = select(i, ...)
            assert(math.abs(actual - value) < 0.01, i .. ": " .. actual .. " != " .. value)
        end
    end
"##;

/// The ends are offsets from the anchor TOPLEFT at (100, 100). The line's
/// parent has scale 2.
const LINE_ON_ANCHOR: &str = r#"
    local root = CreateFrame("Frame", "Issue90Root", UIParent)
    root:SetAllPoints(UIParent)
    Anchor = CreateFrame("Frame", "Issue90Anchor", root)
    Anchor:SetSize(400, 200)
    Anchor:SetPoint("TOPLEFT", root, "TOPLEFT", 100, -100)
    local owner = CreateFrame("Frame", "Issue90Owner", root)
    owner:SetScale(2)
    owner:SetSize(10, 10)
    owner:SetPoint("CENTER")
    Line = owner:CreateLine("Issue90Line", "ARTWORK")
    Line:SetColorTexture(0.25, 0.6, 1, 1)
    Line:SetThickness(4)
"#;

fn line_on_anchor(lua: &str) -> WowLuaEnv {
    let env = env_with(LINE_ON_ANCHOR);
    env.exec(NEAR).unwrap();
    env.exec(lua).unwrap();
    env
}

/// VERIFIED (clean-room 152): a line that ignores its parent's scale has
/// unscaled offsets, its own scale still applies to the thickness, and the
/// getters divide by its effective scale. The rect has no thickness.
#[test]
fn issue90_line_rect_follows_the_ignore_parent_scale_flag() {
    let env = line_on_anchor(
        r#"
        Line:SetStartPoint("TOPLEFT", Anchor, 20, -50)
        Line:SetEndPoint("TOPLEFT", Anchor, 220, -100)
        "#,
    );
    // Screen ends (140, 200) and (540, 300), effective scale 2.
    env.exec(
        r#"
        Near({ 70, 234, 200, 50 }, Line:GetRect())
        Near({ 70 }, Line:GetLeft())
        Near({ 270 }, Line:GetRight())
        Near({ 284 }, Line:GetTop())
        Near({ 234 }, Line:GetBottom())
        Near({ 170, 259 }, Line:GetCenter())
        Near({ 200, 50 }, Line:GetSize())
        Line:SetIgnoreParentScale(true)
        "#,
    )
    .unwrap();
    // Screen ends (120, 150) and (320, 200), effective scale 1.
    env.exec(
        r#"
        Near({ 120, 568, 200, 50 }, Line:GetRect())
        Near({ 220, 593 }, Line:GetCenter())
        Line:SetScale(0.5)
        Near({ 240, 1136, 400, 100 }, Line:GetRect())
        "#,
    )
    .unwrap();
    let rect = layout_rect(&env, "Issue90Line");
    assert_close(
        &[rect.x, rect.y, rect.width, rect.height],
        &[120.0, 150.0, 200.0, 50.0],
    );
    env.exec("Line:SetIgnoreParentScale(false)").unwrap();
    // Own scale 0.5 in a parent of scale 2: offsets x 2, effective scale 1.
    env.exec("Near({ 140, 468, 400, 100 }, Line:GetRect())")
        .unwrap();
}

/// VERIFIED (clean-room 152): horizontal and vertical lines have a zero height
/// or width, and the thickness only shows in the drawn stroke.
#[test]
fn issue90_axis_line_has_a_rect_of_zero_thickness() {
    let env = line_on_anchor(
        r#"
        Line:SetIgnoreParentScale(true)
        Line:SetScale(0.5)
        Line:SetStartPoint("TOPLEFT", Anchor, 20, -50)
        Line:SetEndPoint("TOPLEFT", Anchor, 220, -50)
        "#,
    );
    env.exec("Near({ 240, 1236, 400, 0 }, Line:GetRect()) assert(Line:IsRectValid())")
        .unwrap();
    assert_close(
        &bounds(&drawn(&build_batch(&env), 0.25)),
        &[120.0, 149.0, 320.0, 151.0],
    );
    env.exec(r#"Line:SetEndPoint("TOPLEFT", Anchor, 20, -150)"#)
        .unwrap();
    env.exec("Near({ 240, 1036, 0, 200 }, Line:GetRect())")
        .unwrap();
}

/// A line without `SetPoint` follows its anchor targets, also after a tick has
/// resolved the moved target, and a region anchored to the line moves with it.
#[test]
fn issue90_line_rect_follows_its_anchor_target() {
    let env = line_on_anchor(
        r#"
        Line:SetStartPoint("TOPLEFT", Anchor, 20, -50)
        Line:SetEndPoint("TOPLEFT", Anchor, 220, -100)
        Near({ 70 }, Line:GetLeft())
        Mark = CreateFrame("Frame", "Issue90Mark", Issue90Root)
        Mark:SetSize(10, 10)
        Mark:SetPoint("CENTER", Line, "CENTER")
        Near({ 335, 513, 10, 10 }, Mark:GetRect())
        Anchor:SetPoint("TOPLEFT", Issue90Root, "TOPLEFT", 200, -100)
        "#,
    );
    env.fire_on_update(0.1).unwrap();
    // The mark first: a query of the line would resolve the line.
    env.exec("Near({ 435, 513, 10, 10 }, Mark:GetRect())")
        .unwrap();
    env.exec("Near({ 120, 234, 200, 50 }, Line:GetRect())")
        .unwrap();
}

/// The window reuses the quads of clean frames, so a moved target must re-emit
/// its line.
#[test]
fn issue90_drawn_line_follows_its_anchor_target() {
    let env = line_on_anchor(
        r#"
        Line:SetStartPoint("TOPLEFT", Anchor, 20, -50)
        Line:SetEndPoint("TOPLEFT", Anchor, 220, -100)
        "#,
    );
    let mut window = window(&env);
    let mut window_bounds = || bounds(&of_red(vertices_of(&window()), 0.25));
    assert_close(&window_bounds(), &[139.03, 196.12, 540.97, 303.88]);
    env.exec(r#"Anchor:SetPoint("TOPLEFT", Issue90Root, "TOPLEFT", 200, -100)"#)
        .unwrap();
    env.fire_on_update(0.1).unwrap();
    assert_close(&window_bounds(), &[239.03, 196.12, 640.97, 303.88]);
}

/// VERIFIED (clean-room 152): with one end the position getters return no
/// values, the size getters 0, and nothing is drawn.
#[test]
fn issue90_line_with_one_end_has_no_rect() {
    for setter in ["SetStartPoint", "SetEndPoint"] {
        let env = line_on_anchor(&format!(r#"Line:{setter}("TOPLEFT", Anchor, 20, -50)"#));
        env.exec(
            r#"
            Near({}, Line:GetRect())
            Near({}, Line:GetLeft())
            Near({}, Line:GetRight())
            Near({}, Line:GetTop())
            Near({}, Line:GetBottom())
            Near({}, Line:GetCenter())
            Near({ 0 }, Line:GetWidth())
            Near({ 0 }, Line:GetHeight())
            "#,
        )
        .unwrap();
        assert!(drawn(&build_batch(&env), 0.25).is_empty(), "{setter}");
    }
}

/// VERIFIED (clean-room 154): with one end and both dimensions, a start is the
/// top-left corner of the rect and an end its bottom-right corner. One dimension
/// gives no rect, and the missing end draws nothing.
#[test]
fn issue90_line_with_one_end_and_a_size_has_a_rect() {
    // The end is at screen (140, 200), effective scale 2.
    let cases = [
        ("SetStartPoint", "70, 274, 30, 10", "85, 279"),
        ("SetEndPoint", "40, 284, 30, 10", "55, 289"),
    ];
    for (setter, rect, center) in cases {
        for size in [
            "Line:SetSize(30, 10)",
            "Line:SetWidth(30) Line:SetHeight(10)",
        ] {
            let env = line_on_anchor(&format!(
                r#"Line:{setter}("TOPLEFT", Anchor, 20, -50) {size}"#
            ));
            env.exec(&format!(
                "Near({{ {rect} }}, Line:GetRect()) Near({{ {center} }}, Line:GetCenter())"
            ))
            .unwrap();
            assert!(drawn(&build_batch(&env), 0.25).is_empty(), "{setter}");
        }
    }
    for size in ["Line:SetWidth(30)", "Line:SetHeight(10)"] {
        let env = line_on_anchor(&format!(
            r#"Line:SetStartPoint("TOPLEFT", Anchor, 20, -50) {size}"#
        ));
        env.exec("Near({}, Line:GetRect()) Near({}, Line:GetCenter())")
            .unwrap();
    }
}

/// An atlas with its size and a texture file give both dimensions.
#[test]
fn issue90_line_with_one_end_takes_its_size_from_atlas_or_file() {
    let directory = tempfile::tempdir().unwrap();
    let addon = directory.path().join("Issue90");
    std::fs::create_dir(&addon).unwrap();
    image::RgbaImage::new(16, 8)
        .save(addon.join("line.png"))
        .unwrap();
    let env = line_on_anchor(r#"Line:SetStartPoint("TOPLEFT", Anchor, 20, -50)"#);
    env.state().borrow_mut().addon_base_paths = vec![directory.path().to_path_buf()];
    env.exec(
        r#"
        Line:SetTexture("Interface/AddOns/Issue90/line.png")
        Near({ 70, 276, 16, 8 }, Line:GetRect())
        Line:SetColorTexture(0.25, 0.6, 1, 1)
        Near({}, Line:GetRect())
        Line:SetAtlas("checkbox-minimal", true)
        local info = C_Texture.GetAtlasInfo("checkbox-minimal")
        Near({ 70, 284 - info.height, info.width, info.height }, Line:GetRect())
        "#,
    )
    .unwrap();
}

/// VERIFIED (clean-room 154): the `SetPoint` family refuses a Line.
#[test]
fn issue90_line_refuses_point_methods() {
    let env = line_on_anchor("");
    env.exec(
        r#"
        for _, name in ipairs({ "SetPoint", "SetAllPoints", "GetPoint", "GetNumPoints" }) do
            local ok, message = pcall(Line[name], Line, "CENTER")
            assert(not ok, name)
            assert(message:find("Wrong object type for function", 1, true), message)
        end
        "#,
    )
    .unwrap();
}

/// VERIFIED (clean-room 154): `ClearAllPoints` clears both ends of a Line and
/// keeps its size.
#[test]
fn issue90_clear_all_points_clears_the_ends_of_a_line() {
    let env = line_on_anchor(
        r#"
        Line:SetSize(30, 10)
        Line:SetStartPoint("TOPLEFT", Anchor, 20, -50)
        Line:SetEndPoint("TOPLEFT", Anchor, 220, -100)
        "#,
    );
    assert!(!drawn(&build_batch(&env), 0.25).is_empty());
    env.exec(
        r##"
        Line:ClearAllPoints()
        assert(select("#", Line:GetStartPoint()) == 0)
        assert(select("#", Line:GetEndPoint()) == 0)
        assert(Line:GetWidth() == 30 and Line:GetHeight() == 10)
        Near({}, Line:GetRect())
        "##,
    )
    .unwrap();
    assert!(drawn(&build_batch(&env), 0.25).is_empty());
}

const LINE_ENDS_XML: &str = r#"<Ui><Frame name="Issue90EndsTemplate" virtual="true">
    <Size x="200" y="100"/>
    <Layers><Layer level="ARTWORK">
        <Texture parentKey="Mark">
            <Size x="10" y="10"/><Anchors><Anchor point="TOPLEFT"/></Anchors>
        </Texture>
        <Line parentKey="Plain"/>
        <Line parentKey="Authored">
            <StartAnchor point="TOP" relativeKey="$parent.Mark" relativePoint="BOTTOM" x="4" y="-2"/>
            <EndAnchor point="LEFT" relativeTo="$parent"><Offset x="1" y="3"/></EndAnchor>
        </Line>
        <Line parentKey="Anchored">
            <Size x="30" y="20"/>
            <Anchors><Anchor point="TOPLEFT" x="5" y="-5"/></Anchors>
        </Line>
        <Line parentKey="All" setAllPoints="true"/>
        <Line parentKey="Unresolved">
            <StartAnchor point="CENTER" relativeTo="Issue90Nothing" x="9"/>
            <EndAnchor point="CENTER" relativeTo="$parent" relativeKey="$parent"/>
        </Line>
        <Line parentKey="Itself"><StartAnchor point="CENTER" relativeKey="Nothing"/></Line>
    </Layer></Layers></Frame></Ui>"#;

fn line_ends_env() -> WowLuaEnv {
    let env = line_on_anchor("");
    let addon = tempfile::tempdir().unwrap();
    let toc = addon.path().join("Issue90.toc");
    std::fs::write(&toc, "## Title: Issue90\nIssue90.xml\n").unwrap();
    std::fs::write(addon.path().join("Issue90.xml"), LINE_ENDS_XML).unwrap();
    load_addon(&env.loader_env(), &toc).unwrap();
    env.exec(
        r#"
        Warnings = {}
        local collector = CreateFrame("Frame")
        collector:RegisterEvent("LUA_WARNING")
        collector:SetScript("OnEvent", function(_, _, message)
            table.insert(Warnings, message)
        end)
        Path = CreateFrame("Frame", nil, Anchor, "Issue90EndsTemplate")
        Path:SetPoint("TOPLEFT")
        function Ends(line, startPoint, startTarget, sx, sy, endPoint, endTarget, ex, ey)
            local point, target, x, y = line:GetStartPoint()
            assert(point == startPoint and target == startTarget and x == sx and y == sy,
                "start " .. tostring(point))
            point, target, x, y = line:GetEndPoint()
            assert(point == endPoint and target == endTarget and x == ex and y == ey,
                "end " .. tostring(point))
        end
        "#,
    )
    .unwrap();
    env
}

/// VERIFIED (clean-room 157): an XML end without an element goes to a corner of
/// the parent. An element anchors to `relativePoint`, or to `point` without it.
#[test]
fn issue90_xml_line_ends() {
    let env = line_ends_env();
    env.exec(
        r#"
        for _, line in ipairs({ Path.Plain, Path.Anchored, Path.All }) do
            Ends(line, "TOPLEFT", Path, 0, 0, "BOTTOMRIGHT", Path, 0, 0)
        end
        Ends(Path.Authored, "BOTTOM", Path.Mark, 4, -2, "LEFT", Path, 1, 3)
        "#,
    )
    .unwrap();
}

/// VERIFIED (clean-room 157): a failed assignment reports and is not retried;
/// the default corner follows, without the offsets.
#[test]
fn issue90_xml_line_end_failures() {
    let env = line_ends_env();
    env.fire_on_update(0.016).unwrap();
    env.exec(
        r#"
        for _, line in ipairs({ Path.Unresolved, Path.Itself }) do
            Ends(line, "TOPLEFT", Path, 0, 0, "BOTTOMRIGHT", Path, 0, 0)
        end
        local all = table.concat(Warnings, "\n")
        for _, text in ipairs({
            ": Couldn't find relative frame: Issue90Nothing",
            ": has relativeTo AND relativeKey (bad dog, no biscuit!)",
            ": anchored to itself: Nothing",
        }) do
            assert(all:find(text, 1, true), all)
        end
        "#,
    )
    .unwrap();
}

/// VERIFIED (clean-room 157): `<Anchors>` and `setAllPoints` anchor the main
/// layout, which places the line once its ends are cleared.
#[test]
fn issue90_xml_line_keeps_its_main_anchors() {
    let env = line_ends_env();
    // `Path` is 200x100 at screen (100, 100), 568 above the bottom.
    env.exec(
        r#"
        Path.Anchored:ClearAllPoints()
        Path.All:ClearAllPoints()
        Path.Plain:ClearAllPoints()
        Near({ 105, 643, 30, 20 }, Path.Anchored:GetRect())
        Near({ 100, 568, 200, 100 }, Path.All:GetRect())
        Near({}, Path.Plain:GetRect())
        "#,
    )
    .unwrap();
}

/// VERIFIED (clean-room 154, 164 and 165): `IsMouseOver` compares strictly with the
/// layout rect, so a horizontal line is never under the pointer and a frame does
/// not hold its edges.
#[test]
fn issue90_line_is_mouse_over_compares_strictly() {
    let env = line_on_anchor(
        r#"
        Line:SetStartPoint("TOPLEFT", Anchor, 20, -50)
        Line:SetEndPoint("TOPLEFT", Anchor, 220, -50)
        -- The other clients answer only for a region with mouse input.
        Line:EnableMouse(true)
        Anchor:EnableMouse(true)
        "#,
    );
    let over = |mouse: (f32, f32), name: &str| {
        env.state().borrow_mut().mouse_position = Some(mouse);
        env.eval::<bool>(&format!("return {name}:IsMouseOver()"))
            .unwrap()
    };
    // Screen ends (140, 200) and (540, 200): on the center line.
    assert!(!over((300.0, 200.0), "Line"));
    env.exec(r#"Line:SetEndPoint("TOPLEFT", Anchor, 20, -100)"#)
        .unwrap();
    assert!(!over((140.0, 250.0), "Line"), "on a vertical line");
    env.exec(r#"Line:SetEndPoint("TOPLEFT", Anchor, 220, -100)"#)
        .unwrap();
    // Rect x 140..540, y 200..300.
    assert!(over((300.0, 250.0), "Line"));
    assert!(!over((140.0, 250.0), "Line"), "left edge of a line");
    assert!(!over((300.0, 300.0), "Line"), "bottom edge of a line");
    assert!(!over((100.0, 250.0), "Anchor"), "left edge of a frame");
    assert!(over((100.5, 250.0), "Anchor"), "inside the left edge");
}

/// VERIFIED (clean-room 164): an end given as point and offsets is on the parent.
#[test]
fn issue90_line_point_without_a_region_is_on_the_parent() {
    let env = line_on_anchor(
        r#"
        Line:SetStartPoint("TOPLEFT", 10, -20)
        Line:SetEndPoint("BOTTOMRIGHT", -5, 8)
        "#,
    );
    env.exec(
        r#"
        local parent = Line:GetParent()
        local point, target, x, y = Line:GetStartPoint()
        assert(point == "TOPLEFT" and target == parent and x == 10 and y == -20)
        point, target, x, y = Line:GetEndPoint()
        assert(point == "BOTTOMRIGHT" and target == parent and x == -5 and y == 8)

        local left, bottom, width, height = Line:GetRect()
        assert(left, "the line has a rect")
        Line:SetStartPoint("TOPLEFT", parent, 10, -20)
        Line:SetEndPoint("BOTTOMRIGHT", parent, -5, 8)
        Near({ left, bottom, width, height }, Line:GetRect())
        "#,
    )
    .unwrap();
}

#[test]
fn issue90_only_a_line_has_a_hit_rect_thickness() {
    let env = line_on_anchor("");
    env.exec(
        r#"
        assert(Line:GetHitRectThickness() == 0)
        Line:SetHitRectThickness(6)
        assert(Line:GetHitRectThickness() == 6)
        assert(Anchor.SetHitRectThickness == nil and Anchor.GetHitRectThickness == nil)
        "#,
    )
    .unwrap();
}

/// VERIFIED (clean-room 154): the bounds of the parent hold the layout rect of a
/// horizontal line, without its thickness.
#[test]
fn issue90_parent_bounds_include_a_horizontal_line() {
    let env = line_on_anchor(
        r#"
        Line:SetStartPoint("TOPLEFT", Anchor, 20, -50)
        Line:SetEndPoint("TOPLEFT", Anchor, 220, -50)
        "#,
    );
    // Screen: the line at x 140..540, y 200; its parent at x 502..522,
    // y 374..394, with effective scale 2.
    env.exec(
        r#"
        Near({ 70, 187, 200, 97 }, Line:GetParent():GetBoundsRect())
        Line:Hide()
        Near({ 251, 187, 10, 10 }, Line:GetParent():GetBoundsRect())
        "#,
    )
    .unwrap();
}

//! Animations move what is drawn and keep the layout (clean-room 132, 136).
#![cfg(feature = "gui")]

use super::issue90_line_tests::{
    assert_close, bounds, build_batch_of, drawn, env_with, layout_rect, window,
};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::{QuadBatch, QuadVertex};

/// A frame at (200, 200), 100x100, under a root that fills the screen.
const SCENE: &str = r#"
    Root = CreateFrame("Frame", "AnimRoot", UIParent)
    Root:SetAllPoints(UIParent)
    Owner = CreateFrame("Frame", "AnimOwner", Root)
    Owner:SetSize(100, 100)
    Owner:SetPoint("TOPLEFT", Root, "TOPLEFT", 200, -200)
    function Square(owner, name, red, relative, x, y)
        local texture = owner:CreateTexture(name)
        texture:SetColorTexture(red, 0.6, 1, 1)
        texture:SetSize(20, 20)
        texture:SetPoint("TOPLEFT", relative, "TOPLEFT", x, y)
        return texture
    end
    Group = Owner:CreateAnimationGroup()
"#;

/// Run `setup` on the scene, play `Group` for half of its two seconds.
fn played(setup: &str) -> WowLuaEnv {
    let env = env_with(SCENE);
    env.exec(setup).unwrap();
    env.exec("Group:Play()").unwrap();
    env.fire_on_update(1.0).unwrap();
    env
}

fn square(env: &WowLuaEnv, red: f32) -> Vec<QuadVertex> {
    drawn(&build_batch_of(env, "AnimRoot"), red)
}

const MOVE: &str = r#"
    local move = Group:CreateAnimation("Translation")
    move:SetOffset(30, 40)
    move:SetDuration(2)
"#;

#[test]
fn translation_moves_descendants_wherever_they_are_anchored() {
    let env = played(&format!(
        r#"
        Square(Owner, "AnimInside", 0.25, Owner, 10, -10)
        Square(Owner, "AnimOutside", 0.5, Root, 500, -100)
        {MOVE}
        "#
    ));
    assert_close(&bounds(&square(&env, 0.25)), &[225.0, 190.0, 245.0, 210.0]);
    assert_close(&bounds(&square(&env, 0.5)), &[515.0, 80.0, 535.0, 100.0]);
    assert_eq!(layout_rect(&env, "AnimInside").x, 210.0);
    assert_eq!(layout_rect(&env, "AnimOutside").y, 100.0);
    env.exec("assert(AnimInside:GetLeft() == 210 and AnimOwner:GetLeft() == 200)")
        .unwrap();
    env.exec("Group:Stop()").unwrap();
    assert_close(&bounds(&square(&env, 0.25)), &[210.0, 210.0, 230.0, 230.0]);
}

#[test]
fn a_mask_moves_with_its_translated_frame() {
    let env = played(&format!(
        r#"
        local texture = Square(Owner, "AnimMasked", 0.25, Owner, 10, -10)
        local mask = Owner:CreateMaskTexture()
        mask:SetTexture("Interface\\CharacterFrame\\TempPortraitAlphaMask")
        mask:SetSize(20, 20)
        mask:SetPoint("TOPLEFT", Owner, "TOPLEFT", 10, -10)
        texture:AddMaskTexture(mask)
        {MOVE}
        "#
    ));
    let vertices = square(&env, 0.25);
    assert_close(&bounds(&vertices), &[225.0, 190.0, 245.0, 210.0]);
    for vertex in vertices {
        let [x, y] = vertex.position;
        assert_close(
            &vertex.mask_tex_coords,
            &[(x - 225.0) / 20.0, (y - 190.0) / 20.0],
        );
    }
}

#[test]
fn a_region_moved_into_a_clip_is_drawn() {
    let env = played(&format!(
        r#"
        Owner:SetClipsChildren(true)
        local child = CreateFrame("Frame", nil, Owner)
        child:SetAllPoints(Owner)
        Square(child, "AnimEntering", 0.25, Owner, -30, -10)
        Group = child:CreateAnimationGroup()
        {MOVE}
        move:SetOffset(100, 0)
        "#
    ));
    assert_close(&bounds(&square(&env, 0.25)), &[220.0, 210.0, 240.0, 230.0]);
}

/// Scale x from 1 to 3 over two seconds: a factor of 2 after one.
const WIDEN: &str = r#"
    local scale = Group:CreateAnimation("Scale")
    scale:SetScaleFrom(1, 1)
    scale:SetScaleTo(3, 1)
    scale:SetDuration(2)
"#;

#[test]
fn a_frame_scale_uses_the_pivot_of_each_region() {
    let env = played(&format!(
        r#"
        Square(Owner, "AnimNear", 0.25, Owner, 10, -10)
        Square(Owner, "AnimFar", 0.5, Owner, 60, -60)
        {WIDEN}
        "#
    ));
    assert_close(&bounds(&square(&env, 0.25)), &[200.0, 210.0, 240.0, 230.0]);
    assert_close(&bounds(&square(&env, 0.5)), &[250.0, 260.0, 290.0, 280.0]);
    assert_eq!(layout_rect(&env, "AnimNear").width, 20.0);
    env.exec("Group:Stop()").unwrap();
    assert_close(&bounds(&square(&env, 0.25)), &[210.0, 210.0, 230.0, 230.0]);
}

#[test]
fn a_scale_origin_is_a_point_of_the_region() {
    let env = played(&format!(
        r#"
        Square(Owner, "AnimCorner", 0.25, Owner, 10, -10)
        {WIDEN}
        scale:SetOrigin("TOPLEFT", 0, 0)
        "#
    ));
    assert_close(&bounds(&square(&env, 0.25)), &[210.0, 210.0, 250.0, 230.0]);
}

/// VERIFIED (clean-room 136): 1/64 raw unit is 20 layout units.
#[test]
fn origin_offsets_are_raw_units() {
    let env = played(&format!(
        r#"
        Square(Owner, "AnimOffset", 0.25, Owner, 10, -10)
        {WIDEN}
        scale:SetOrigin("CENTER", 0.015625, 0)
        "#
    ));
    assert_close(&bounds(&square(&env, 0.25)), &[180.0, 210.0, 220.0, 230.0]);
}

#[test]
fn a_scaled_mask_cuts_in_its_drawn_place() {
    let env = played(&format!(
        r#"
        local texture = Square(Owner, "AnimMasked", 0.25, Owner, 10, -10)
        local mask = Owner:CreateMaskTexture()
        mask:SetTexture("Interface\\CharacterFrame\\TempPortraitAlphaMask")
        mask:SetSize(20, 20)
        mask:SetPoint("TOPLEFT", Owner, "TOPLEFT", 10, -10)
        texture:AddMaskTexture(mask)
        {WIDEN}
        "#
    ));
    let vertices = square(&env, 0.25);
    assert_close(&bounds(&vertices), &[200.0, 210.0, 240.0, 230.0]);
    for vertex in vertices {
        let [x, y] = vertex.position;
        assert_close(
            &vertex.mask_tex_coords,
            &[(x - 200.0) / 40.0, (y - 210.0) / 20.0],
        );
    }
}

/// 0 to 180 degrees over two seconds: 90 after one.
const TURN: &str = r#"
    local turn = Group:CreateAnimation("Rotation")
    turn:SetDegrees(180)
    turn:SetDuration(2)
"#;

/// A 40x20 square at `Owner` (210, 210), with the turn played half way.
fn turned(origin: &str) -> wow_ui_sim::lua_api::WowLuaEnv {
    played(&format!(
        r#"
        local texture = Square(Owner, "AnimWide", 0.25, Owner, 10, -10)
        texture:SetWidth(40)
        {TURN}
        {origin}
        "#
    ))
}

#[test]
fn a_texture_turns_its_quad_counter_clockwise() {
    let env = turned("");
    let vertices = square(&env, 0.25);
    assert_close(&bounds(&vertices), &[220.0, 200.0, 240.0, 240.0]);
    // The corner of the first texel was top left and is bottom left now.
    let first = vertices
        .iter()
        .find(|v| v.tex_coords == [0.0, 0.0])
        .unwrap();
    assert_close(&first.position, &[220.0, 240.0]);
}

#[test]
fn a_rotation_origin_is_a_point_of_the_quad() {
    let env = turned(r#"turn:SetOrigin("TOPLEFT", 0, 0)"#);
    assert_close(&bounds(&square(&env, 0.25)), &[210.0, 170.0, 230.0, 210.0]);
}

#[test]
fn a_frame_rotation_turns_each_region_about_itself() {
    let env = played(&format!(
        r#"
        local near = Square(Owner, "AnimNear", 0.25, Owner, 10, -10)
        local far = Square(Owner, "AnimFar", 0.5, Owner, 60, -60)
        near:SetWidth(40)
        far:SetWidth(40)
        {TURN}
        "#
    ));
    assert_close(&bounds(&square(&env, 0.25)), &[220.0, 200.0, 240.0, 240.0]);
    assert_close(&bounds(&square(&env, 0.5)), &[270.0, 250.0, 290.0, 290.0]);
}

/// A hidden region is not marked for a redraw by its animations; `Show` marks it.
#[test]
fn the_first_picture_after_show_has_the_present_cell_and_alpha() {
    let env = env_with(SCENE);
    env.exec(
        r#"
        local picture = Owner:CreateTexture()
        picture:SetTexture("Interface/AddOns/AnimTest/cells")
        picture:SetAllPoints()
        local function add(kind)
            local animation = Group:CreateAnimation(kind)
            animation:SetTarget(picture)
            animation:SetDuration(1)
            return animation
        end
        local fade = add("Alpha")
        fade:SetFromAlpha(1)
        fade:SetToAlpha(0)
        local book = add("FlipBook")
        book:SetFlipBookRows(1)
        book:SetFlipBookColumns(4)
        book:SetFlipBookFrames(4)
        Group:Play()
        "#,
    )
    .unwrap();
    let mut window = window(&env);
    assert_cell(&window(), [0.0, 0.25], 1.0);
    env.exec("Owner:Hide()").unwrap();
    assert!(cells_of(&window()).is_empty());
    env.fire_on_update(0.6).unwrap();
    assert!(cells_of(&window()).is_empty());
    env.exec("Owner:Show()").unwrap();
    assert_cell(&window(), [0.5, 0.75], 0.4);
}

/// The vertices of the test texture; the picture also has the backdrop of the window.
fn cells_of(picture: &[QuadBatch]) -> Vec<QuadVertex> {
    let of_batch = |batch: &QuadBatch| {
        let requests = batch.texture_requests.iter();
        let own = requests.filter(|request| request.path.ends_with("AnimTest/cells"));
        own.flat_map(|request| {
            let start = request.vertex_start as usize;
            batch.vertices[start..start + request.vertex_count as usize].to_vec()
        })
        .collect::<Vec<_>>()
    };
    picture.iter().flat_map(of_batch).collect()
}

/// The left and right edge of the drawn part of the file, and the alpha.
fn assert_cell(picture: &[QuadBatch], [left, right]: [f32; 2], alpha: f32) {
    let vertices = cells_of(picture);
    let across = || vertices.iter().map(|vertex| vertex.tex_coords[0]);
    let drawn = [
        across().fold(f32::MAX, f32::min),
        across().fold(f32::MIN, f32::max),
    ];
    assert_close(&drawn, &[left, right]);
    for vertex in vertices {
        let drawn_alpha = vertex.color[3];
        assert!((drawn_alpha - alpha).abs() < 0.003, "alpha {drawn_alpha}");
    }
}

//! Which masks cut a region and what a clip keeps, read from the output quads.
#![cfg(feature = "gui")]

use super::issue90_line_tests::{assert_close, bounds, build_batch_of, drawn, env_with};
use crate::render::QuadVertex;
use wow_ui_sim::lua_api::WowLuaEnv;

/// An owner at (200, 200), 100x100, under a root that fills the screen.
const SCENE: &str = r#"
    Root = CreateFrame("Frame", "MaskRoot", UIParent)
    Root:SetAllPoints(UIParent)
    Owner = CreateFrame("Frame", "MaskOwner", Root)
    Owner:SetSize(100, 100)
    Owner:SetPoint("TOPLEFT", Root, "TOPLEFT", 200, -200)
    function Square(owner, red, x, y)
        local texture = owner:CreateTexture()
        texture:SetColorTexture(red, 0.6, 1, 1)
        texture:SetSize(20, 20)
        texture:SetPoint("TOPLEFT", Owner, "TOPLEFT", x, y)
        return texture
    end
    function Mask(owner, size, x, y)
        local mask = owner:CreateMaskTexture()
        mask:SetTexture("Interface\\CharacterFrame\\TempPortraitAlphaMask")
        mask:SetSize(size, size)
        mask:SetPoint("TOPLEFT", Owner, "TOPLEFT", x, y)
        return mask
    end
"#;

/// A square at (210, 210) to (230, 230) under three masks, which cut 5 pixels
/// off its left, its top and its right.
const THREE_MASKS: &str = r#"
    Texture = Square(Owner, 0.25, 10, -10)
    Masks = { Mask(Owner, 100, 15, 0), Mask(Owner, 100, 0, -15), Mask(Owner, 100, -75, 0) }
    for _, mask in ipairs(Masks) do Texture:AddMaskTexture(mask) end
"#;

const ALL_SHOWN: [f32; 4] = [215.0, 215.0, 225.0, 230.0];

fn scene(setup: &str) -> WowLuaEnv {
    let env = env_with(SCENE);
    env.exec(setup).unwrap();
    env
}

fn square(env: &WowLuaEnv, red: f32) -> Vec<QuadVertex> {
    drawn(&build_batch_of(env, "MaskRoot"), red)
}

#[test]
fn a_hidden_mask_does_not_cut_at_any_position() {
    let env = scene(THREE_MASKS);
    assert_close(&bounds(&square(&env, 0.25)), &ALL_SHOWN);
    let without = [
        (1, [210.0, 215.0, 225.0, 230.0]),
        (2, [215.0, 210.0, 225.0, 230.0]),
        (3, [215.0, 215.0, 230.0, 230.0]),
    ];
    for (position, expected) in without {
        env.exec(&format!("Masks[{position}]:Hide()")).unwrap();
        let vertices = square(&env, 0.25);
        assert_close(&bounds(&vertices), &expected);
        // The two shown masks take the first two slots.
        for vertex in vertices {
            assert_eq!(vertex.mask_tex_index, -2);
            assert_eq!(vertex.extra_mask_tex_index, [-2, -1, -1]);
        }
        env.exec(&format!("Masks[{position}]:Show()")).unwrap();
        assert_close(&bounds(&square(&env, 0.25)), &ALL_SHOWN);
    }
}

/// The third added mask takes the fourth slot, behind the mask of `SetMask`.
#[test]
fn the_own_mask_and_three_added_masks_all_cut() {
    let env = scene(THREE_MASKS);
    env.exec(r#"Texture:SetMask("Interface\\CharacterFrame\\TempPortraitAlphaMask")"#)
        .unwrap();
    let vertices = square(&env, 0.25);
    assert_close(&bounds(&vertices), &ALL_SHOWN);
    for vertex in vertices {
        assert_eq!(vertex.mask_tex_index, -2);
        assert_eq!(vertex.extra_mask_tex_index, [-2, -2, -2]);
    }
}

#[test]
fn a_region_with_only_hidden_masks_is_whole_and_unmasked() {
    let env = scene(THREE_MASKS);
    env.exec("for _, mask in ipairs(Masks) do mask:Hide() end")
        .unwrap();
    let vertices = square(&env, 0.25);
    assert_close(&bounds(&vertices), &[210.0, 210.0, 230.0, 230.0]);
    for vertex in vertices {
        assert_eq!(vertex.mask_tex_index, -1);
        assert_eq!(vertex.extra_mask_tex_index, [-1, -1, -1]);
    }
}

/// Clean-room 188, INFERRED: only the own shown flag of a mask counts.
#[test]
fn a_shown_mask_cuts_under_a_hidden_parent_and_at_alpha_zero() {
    let env = scene(
        r#"
        Texture = Square(Owner, 0.25, 10, -10)
        Holder = CreateFrame("Frame", nil, Owner)
        Holder:SetAllPoints(Owner)
        Held = Mask(Holder, 100, 15, 0)
        Texture:AddMaskTexture(Held)
        "#,
    );
    for change in ["Holder:Hide()", "Holder:SetAlpha(0)", "Held:SetAlpha(0)"] {
        env.exec(change).unwrap();
        assert_close(&bounds(&square(&env, 0.25)), &[215.0, 210.0, 230.0, 230.0]);
    }
    env.exec("Held:Hide()").unwrap();
    assert_close(&bounds(&square(&env, 0.25)), &[210.0, 210.0, 230.0, 230.0]);
}

/// A square at (190, 210) to (210, 230) under `Child`, which its parent at
/// x = 200 clips.
const CLIPPED: &str = r#"
    Owner:SetClipsChildren(true)
    Child = CreateFrame("Frame", nil, Owner)
    Child:SetAllPoints(Owner)
    Texture = Square(Child, 0.25, -10, -10)
"#;

/// The summed area of the drawn triangles: more than the covered area when
/// triangles lie on each other.
fn drawn_area(vertices: &[QuadVertex]) -> f32 {
    let area = |triangle: &[QuadVertex]| {
        let [a, b, c] = [0, 1, 2].map(|corner| triangle[corner].position);
        ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs() / 2.0
    };
    vertices.chunks_exact(3).map(area).sum()
}

#[test]
fn a_clip_after_two_masks_draws_the_cut_area_once() {
    let env = scene(&format!(
        r#"{CLIPPED}
        Texture:AddMaskTexture(Mask(Child, 40, -20, 0))
        Texture:AddMaskTexture(Mask(Child, 16, -10, -12))
        "#
    ));
    let vertices = square(&env, 0.25);
    assert_close(&bounds(&vertices), &[200.0, 212.0, 206.0, 228.0]);
    assert_close(&[drawn_area(&vertices)], &[96.0]);
    for vertex in vertices {
        let [x, y] = vertex.position;
        let first = [(x - 180.0) / 40.0, (y - 200.0) / 40.0];
        let second = [(x - 190.0) / 16.0, (y - 212.0) / 16.0];
        assert_close(&vertex.mask_tex_coords, &first);
        assert_close(&vertex.extra_mask_tex_coords[0], &second);
    }
}

#[test]
fn a_clip_after_an_animated_mask_draws_the_cut_area_once() {
    let env = scene(&format!(
        r#"{CLIPPED}
        local holder = CreateFrame("Frame", nil, Child)
        holder:SetAllPoints(Child)
        Texture:AddMaskTexture(Mask(holder, 16, -10, -12))
        local group = holder:CreateAnimationGroup()
        local move = group:CreateAnimation("Translation")
        move:SetOffset(8, 0)
        move:SetDuration(2)
        group:Play()
        "#
    ));
    env.fire_on_update(1.0).unwrap();
    let vertices = square(&env, 0.25);
    assert_close(&bounds(&vertices), &[200.0, 212.0, 210.0, 228.0]);
    assert_close(&[drawn_area(&vertices)], &[160.0]);
    for vertex in vertices {
        let [x, y] = vertex.position;
        let mask = [(x - 194.0) / 16.0, (y - 212.0) / 16.0];
        assert_close(&vertex.mask_tex_coords, &mask);
    }
}

/// A quarter turn puts the left edge of the mask at the bottom, a half turn at the right.
#[test]
fn a_turned_mask_cuts_with_its_turned_image() {
    let env = scene(
        r#"
        Texture = Square(Owner, 0.25, 10, -10)
        Turned = Mask(Owner, 100, 0, 0)
        Texture:AddMaskTexture(Turned)
        "#,
    );
    let quarter = |x: f32, y: f32| [1.0 - y, x];
    let half = |x: f32, y: f32| [1.0 - x, 1.0 - y];
    let turns: [(&str, &dyn Fn(f32, f32) -> [f32; 2]); 2] =
        [("math.pi / 2", &quarter), ("math.pi", &half)];
    for (angle, expected) in turns {
        env.exec(&format!("Turned:SetRotation({angle})")).unwrap();
        let vertices = square(&env, 0.25);
        assert_close(&bounds(&vertices), &[210.0, 210.0, 230.0, 230.0]);
        for vertex in vertices {
            let [x, y] = vertex.position;
            let uv = expected((x - 200.0) / 100.0, (y - 200.0) / 100.0);
            assert_close(&vertex.mask_tex_coords, &uv);
        }
    }
}

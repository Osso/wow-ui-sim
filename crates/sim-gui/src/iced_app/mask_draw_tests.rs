//! Which masks cut a region, read from the output quads.
#![cfg(feature = "gui")]

use super::issue90_line_tests::{assert_close, bounds, build_batch_of, drawn, env_with};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::QuadVertex;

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
            assert_eq!(vertex.extra_mask_tex_index, [-2, -1]);
        }
        env.exec(&format!("Masks[{position}]:Show()")).unwrap();
        assert_close(&bounds(&square(&env, 0.25)), &ALL_SHOWN);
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
        assert_eq!(vertex.extra_mask_tex_index, [-1, -1]);
    }
}

#[test]
fn a_mask_of_a_hidden_frame_does_not_cut() {
    let env = scene(
        r#"
        Texture = Square(Owner, 0.25, 10, -10)
        Holder = CreateFrame("Frame", nil, Owner)
        Holder:SetAllPoints(Owner)
        Texture:AddMaskTexture(Mask(Owner, 100, 0, -15))
        Texture:AddMaskTexture(Mask(Holder, 100, 15, 0))
        "#,
    );
    assert_close(&bounds(&square(&env, 0.25)), &[215.0, 215.0, 230.0, 230.0]);
    env.exec("Holder:Hide()").unwrap();
    assert_close(&bounds(&square(&env, 0.25)), &[210.0, 215.0, 230.0, 230.0]);
}

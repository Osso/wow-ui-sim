//! Wrap mode state of SetTexture and SetAtlas (issue #89, item 54).

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::widget::WrapMode;

const FILE: &str = r#""Interface\\Buttons\\WHITE8X8""#;

fn modes_after(script: &str) -> [WrapMode; 2] {
    let env = WowLuaEnv::new().unwrap();
    env.exec("Tex = UIParent:CreateTexture('WrapModeTexture')")
        .unwrap();
    env.exec(script).unwrap();
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("WrapModeTexture").unwrap();
    state.widgets.get(id).unwrap().wrap_modes
}

#[test]
fn set_texture_selects_wrap_modes() {
    use WrapMode::*;
    for (arguments, expected) in [
        ("", [Clamp, Clamp]),
        (", nil, 'REPEAT'", [Clamp, Repeat]),
        (", true, false", [Repeat, Clamp]),
        (", 'MIRROR', 'CLAMPTOBLACK'", [Mirror, ClampToBlack]),
        (
            ", 'CLAMPTOBLACKADDITIVE', 'CLAMPTOWHITE'",
            [ClampToBlackAdditive, ClampToWhite],
        ),
    ] {
        let modes = modes_after(&format!("Tex:SetTexture({FILE}{arguments})"));
        assert_eq!(modes, expected, "{arguments}");
    }
}

#[test]
fn clearing_the_texture_keeps_its_wrap_modes() {
    let modes = modes_after(&format!(
        "Tex:SetTexture({FILE}, 'REPEAT', 'MIRROR') Tex:SetTexture(nil)"
    ));
    assert_eq!(modes, [WrapMode::Repeat, WrapMode::Mirror]);
}

#[test]
fn set_atlas_changes_only_given_or_forced_wrap_modes() {
    let atlas = "ui-hud-cooldownmanager-bar";
    let base = format!("Tex:SetTexture({FILE}, 'REPEAT', 'MIRROR')");
    let kept = modes_after(&format!(
        "{base} Tex:SetAtlas('{atlas}') assert(Tex:GetAtlas())"
    ));
    assert_eq!(kept, [WrapMode::Repeat, WrapMode::Mirror]);
    let given = modes_after(&format!(
        "{base} Tex:SetAtlas('{atlas}', false, nil, nil, 'CLAMP')"
    ));
    assert_eq!(given, [WrapMode::Clamp, WrapMode::Mirror]);
    let forced = modes_after("Tex:SetAtlas('_128-RedButton-Center')");
    assert_eq!(forced, [WrapMode::Repeat, WrapMode::Clamp]);
}

#[test]
fn wrap_arguments_leave_the_tile_flags_alone() {
    let env = WowLuaEnv::new().unwrap();
    let flags: (bool, bool) = env
        .eval(&format!(
            r#"
            local tex = UIParent:CreateTexture()
            tex:SetVertTile(true)
            tex:SetTexture({FILE}, true, false)
            return tex:GetHorizTile(), tex:GetVertTile()
            "#
        ))
        .unwrap();
    assert_eq!(flags, (false, true));
}

#[test]
fn clearing_a_cleared_repeat_texture_does_not_redraw() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(&format!(
        "Tex = UIParent:CreateTexture() Tex:SetTexture({FILE}, 'REPEAT', 'REPEAT') Tex:SetTexture(nil)"
    ))
    .unwrap();
    env.state().borrow().widgets.take_render_dirty_batch();
    env.exec("Tex:SetTexture(nil)").unwrap();
    assert!(!env.state().borrow().widgets.has_dirty_frames());
    env.exec(&format!("Tex:SetTexture({FILE})")).unwrap();
    assert!(env.state().borrow().widgets.has_dirty_frames());
}

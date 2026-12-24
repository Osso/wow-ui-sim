//! Filter mode state of SetTexture and SetAtlas (issue #89).

use wow_ui_sim::lua_api::WowLuaEnv;

const FILE: &str = r#""Interface\\Buttons\\WHITE8X8""#;
const OTHER: &str = r#""Interface\\Buttons\\UI-Panel-Button-Up""#;
const ATLAS: &str = "common-button-tertiary-normal";

fn env_with_texture() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec("Tex = UIParent:CreateTexture('FilterModeTexture')")
        .unwrap();
    env
}

fn nearest(env: &WowLuaEnv) -> bool {
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("FilterModeTexture").unwrap();
    state.widgets.get(id).unwrap().nearest_filter
}

fn nearest_after(script: &str) -> bool {
    let env = env_with_texture();
    env.exec(script).unwrap();
    nearest(&env)
}

#[test]
fn set_texture_selects_nearest_in_any_case_and_linear_otherwise() {
    for (filter, expected) in [
        ("'NEAREST'", true),
        ("'nearest'", true),
        ("'LINEAR'", false),
        ("'TRILINEAR'", false),
        ("'bogus'", false),
        ("nil", false),
    ] {
        let script = format!("Tex:SetTexture({FILE}, nil, nil, {filter})");
        assert_eq!(nearest_after(&script), expected, "{filter}");
    }
}

#[test]
fn same_file_and_wrap_modes_keep_the_filter() {
    let first = format!("Tex:SetTexture({FILE}, nil, nil, 'NEAREST')");
    assert!(nearest_after(&format!("{first} Tex:SetTexture({FILE})")));
    let rewrapped = format!("{first} Tex:SetTexture({FILE}, 'REPEAT')");
    assert!(!nearest_after(&rewrapped));
    let replaced = format!("{first} Tex:SetTexture({OTHER})");
    assert!(!nearest_after(&replaced));
}

#[test]
fn clearing_the_texture_keeps_its_filter() {
    let script = format!("Tex:SetTexture({FILE}, nil, nil, 'NEAREST') Tex:SetTexture(nil)");
    assert!(nearest_after(&script));
}

#[test]
fn set_atlas_requests_linear_unless_the_atlas_and_wrap_modes_stay() {
    let first = format!("Tex:SetAtlas('{ATLAS}', false, 'NEAREST')");
    assert!(nearest_after(&first));
    assert!(nearest_after(&format!("{first} Tex:SetAtlas('{ATLAS}')")));
    let other = format!("{first} Tex:SetAtlas('_128-RedButton-Center')");
    assert!(!nearest_after(&other));
}

#[test]
fn a_repeated_set_texture_with_another_filter_does_not_redraw() {
    let env = env_with_texture();
    env.exec(&format!("Tex:SetTexture({FILE}, nil, nil, 'NEAREST')"))
        .unwrap();
    env.state().borrow().widgets.take_render_dirty_batch();
    env.exec(&format!("Tex:SetTexture({FILE}, nil, nil, 'LINEAR')"))
        .unwrap();
    assert!(!env.state().borrow().widgets.has_dirty_frames());
    assert!(nearest(&env));
}

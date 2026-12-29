//! Text that native code makes uses the GlobalColor rows of the client, so a
//! changed Lua colour global has no effect. Wrath has no such rows.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

const FLASH_OF_LIGHT: u32 = 19750;

fn first_line_color(env: &WowLuaEnv) -> (f32, f32, f32) {
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    state.tooltips.get(&id).unwrap().lines[0].left_color
}

#[test]
fn changed_normal_font_global_does_not_change_the_default_tooltip_line() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("NORMAL_FONT_COLOR = {r=0, g=0, b=1, a=1}; GameTooltip:AddLine('x')")
        .unwrap();
    // The row is yellow (ffffd200 or ffffd100), not the blue of the global.
    let (r, _, b) = first_line_color(&env);
    assert!(r > 0.99 && b < 0.01, "{r} {b}");
}

#[test]
fn changed_highlight_global_does_not_change_the_spell_name_line() {
    let env = crate::common::env_with_tooltip_data();
    env.exec(&format!(
        "HIGHLIGHT_FONT_COLOR = {{r=0, g=0, b=1, a=1}}
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        GameTooltip:SetSpellByID({FLASH_OF_LIGHT})"
    ))
    .unwrap();
    assert_eq!(first_line_color(&env), (1.0, 1.0, 1.0));
}

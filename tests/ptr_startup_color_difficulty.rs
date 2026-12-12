//! PTR ColorUtilDocumentation.lua:91,107,124 and InstanceDocumentation.lua:85.
#![cfg(feature = "client-ptr")]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn ptr_color_codes_and_wrapping_follow_the_supplied_color() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local function check(text, color, code)
            assert(C_ColorUtil.GenerateTextColorCode(color) == code)
            local expected = '|c' .. code .. text .. '|r'
            assert(C_ColorUtil.WrapTextInColor(text, color) == expected)
            assert(C_ColorUtil.WrapTextInColorCode(text, code) == expected)
        end
        check('Ready', {r=1, g=0.5, b=0, a=0.25}, 'ffff7f00')
        check('Go', {r=0.25, g=0.5, b=0.75}, 'ff3f7fbf')
        assert(C_ColorUtil.WrapTextInColorCode('', 'ffff7f00') == '|cffff7f00|r')
    "#,
    )
    .unwrap();
}

#[test]
fn ptr_get_dungeon_difficulty_id_reads_current_and_selected_state() {
    let env = WowLuaEnv::new().unwrap();
    let difficulty = || env.eval::<i32>("return GetDungeonDifficultyID()").unwrap();
    env.state().borrow_mut().world.instance_difficulty = 0;
    assert_eq!(difficulty(), 1);
    env.state().borrow_mut().world.instance_difficulty = 2;
    assert_eq!(difficulty(), 2);
    env.state().borrow_mut().world.selected_dungeon_difficulty = Some(23);
    assert_eq!(difficulty(), 23);
}

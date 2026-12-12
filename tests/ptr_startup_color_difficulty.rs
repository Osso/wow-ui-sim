//! PTR startup color-code and dungeon-difficulty globals.
//!
//! PTR `ColorUtilDocumentation.lua:91,107,124` declares
//! `C_ColorUtil.GenerateTextColorCode`/`WrapTextInColor`/`WrapTextInColorCode`;
//! PTR `Blizzard_SharedXMLBase/Color.lua:57,69,73` calls them. PTR
//! `InstanceDocumentation.lua:85` declares `GetDungeonDifficultyID`, called by
//! `Blizzard_CompactRaidFrameManager.lua:904`.
#![cfg(feature = "client-ptr")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Lua environment should initialize")
}

#[test]
fn ptr_color_util_generates_codes_for_two_distinct_colors() {
    let env = env();
    assert_eq!(
        env.eval::<String>(
            r#"
            if type(C_ColorUtil.GenerateTextColorCode) ~= "function" then return "missing_generate" end
            if C_ColorUtil.GenerateTextColorCode({ r = 1, g = 0.5, b = 0 }) ~= "ffff7f00" then return "orange" end
            if C_ColorUtil.GenerateTextColorCode({ r = 0.25, g = 0.5, b = 0.75 }) ~= "ff3f7fbf" then return "steel" end
            if C_ColorUtil.GenerateTextColorCode({ r = 1, g = 0.5, b = 0, a = 0.25 }) ~= "ffff7f00" then return "alpha_forced" end
            return "ok"
            "#,
        )
        .unwrap(),
        "ok"
    );
}

#[test]
fn ptr_color_util_wraps_text_for_two_distinct_inputs() {
    let env = env();
    assert_eq!(
        env.eval::<String>(
            r#"
            if type(C_ColorUtil.WrapTextInColor) ~= "function" then return "missing_wrap_color" end
            if type(C_ColorUtil.WrapTextInColorCode) ~= "function" then return "missing_wrap_code" end
            if C_ColorUtil.WrapTextInColor("Ready", { r = 1, g = 0.5, b = 0 }) ~= "|cffff7f00Ready|r" then return "wrap_color" end
            if C_ColorUtil.WrapTextInColor("Go", { r = 0.25, g = 0.5, b = 0.75 }) ~= "|cff3f7fbfGo|r" then return "wrap_color_second" end
            if C_ColorUtil.WrapTextInColorCode("Ready", "ff112233") ~= "|cff112233Ready|r" then return "wrap_code" end
            if C_ColorUtil.WrapTextInColorCode("", "ffff7f00") ~= "|cffff7f00|r" then return "wrap_code_empty" end
            return "ok"
            "#,
        )
        .unwrap(),
        "ok"
    );
}

#[test]
fn ptr_get_dungeon_difficulty_id_defaults_to_normal() {
    let env = env();
    assert_eq!(
        env.eval::<String>(
            r#"
            if type(GetDungeonDifficultyID) ~= "function" then return "missing" end
            if GetDungeonDifficultyID() ~= 1 then return "default" end
            return "ok"
            "#,
        )
        .unwrap(),
        "ok"
    );
}

#[test]
fn ptr_get_dungeon_difficulty_id_reads_current_and_selected_state() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        state.world.instance_difficulty = 2;
    }
    assert_eq!(
        env.eval::<String>(
            "if GetDungeonDifficultyID() ~= 2 then return 'current_heroic' end; return 'ok'"
        ),
        Ok("ok".to_string())
    );

    {
        let mut state = env.state().borrow_mut();
        state.world.selected_dungeon_difficulty = Some(23);
    }
    assert_eq!(
        env.eval::<String>(
            "if GetDungeonDifficultyID() ~= 23 then return 'selected_mythic' end; return 'ok'"
        ),
        Ok("ok".to_string())
    );
}

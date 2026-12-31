//! Alt with Up or Down recalls the history of an EditBox (clean-room answer 624).

use super::focused_editbox;
use wow_ui_sim::lua_api::WowLuaEnv;

fn text_after(env: &WowLuaEnv, key: &str) -> String {
    env.send_key_press(key, None).unwrap();
    env.eval("return arrowBox:GetText()").unwrap()
}

fn history_box() -> WowLuaEnv {
    let env = focused_editbox();
    env.exec(
        r#"
        arrowBox:SetHistoryLines(4)
        arrowBox:AddHistoryLine("first")
        arrowBox:AddHistoryLine("second")
        arrowBox:SetText("draft")
        arrowBox:SetScript("OnArrowPressed", function(_, key)
            table.insert(arrowCalls, key .. arrowBox:GetCursorPosition())
            return true
        end)
        "#,
    )
    .unwrap();
    env
}

#[test]
fn alt_arrows_recall_history_without_the_script_in_both_modes() {
    for mode in ["true", "false"] {
        let env = history_box();
        env.exec(&format!("arrowBox:SetAltArrowKeyMode({mode})"))
            .unwrap();
        assert_eq!(text_after(&env, "ALT-UP"), "second", "mode {mode}");
        assert_eq!(text_after(&env, "ALT-UP"), "first", "mode {mode}");
        assert_eq!(text_after(&env, "ALT-DOWN"), "second", "mode {mode}");
        assert_eq!(env.eval::<i32>("return #arrowCalls").unwrap(), 0);
    }
}

#[test]
fn plain_arrows_recall_nothing_and_the_caret_moves_before_the_script() {
    let env = history_box();
    env.exec("arrowBox:SetCursorPosition(2)").unwrap();
    for key in ["UP", "DOWN", "LEFT", "RIGHT"] {
        assert_eq!(text_after(&env, key), "draft", "{key}");
    }
    let calls: String = env.eval("return table.concat(arrowCalls, ',')").unwrap();
    assert_eq!(calls, "UP2,DOWN2,LEFT1,RIGHT2");
    env.exec("arrowBox:SetAltArrowKeyMode(true)").unwrap();
    assert_eq!(text_after(&env, "UP"), "draft");
    assert_eq!(env.eval::<i32>("return #arrowCalls").unwrap(), 4);
}

#[test]
fn a_box_that_blocks_lua_text_recalls_no_history() {
    let env = history_box();
    env.exec("arrowBox:SetSecurityDisableSetText(true)")
        .unwrap();
    assert_eq!(text_after(&env, "ALT-UP"), "draft");
}

#[test]
fn alt_up_in_the_chat_box_shows_the_last_message() {
    let env = crate::common::panel_fixtures::started_panel_env();
    env.exec(
        r#"
        arrowBox = ChatFrame1EditBox
        arrowBox:Show()
        arrowBox:SetFocus()
        arrowBox:SetText("/say hello")
        "#,
    )
    .unwrap();
    env.send_key_press("ENTER", None).unwrap();
    env.exec("arrowBox:Show(); arrowBox:SetFocus(); assert(arrowBox:GetText() == '')")
        .unwrap();
    let recalled = text_after(&env, "ALT-UP");
    assert!(recalled.contains("hello"), "recalled {recalled:?}");
}

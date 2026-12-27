//! The events of `C_Bank.CloseBankFrame`. Contract: docs/specs/bank-session-access.md.
#![cfg(modern_retail_api)]

use crate::common::event_log;
use wow_ui_sim::lua_api::WowLuaEnv;

const OPEN: &str = "A_Admin.SetBankViewableTypes({Enum.BankType.Character})";

fn sent_by(env: &WowLuaEnv, code: &str) -> Vec<String> {
    event_log::install(env);
    env.exec(code).unwrap();
    event_log::take(env)
}

#[test]
fn an_open_bank_ends_its_interaction_in_the_same_call() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(OPEN).unwrap();
    let close = "C_Bank.CloseBankFrame() assert(not C_Bank.AreAnyBankTypesViewable())";
    assert_eq!(
        sent_by(&env, close),
        [
            "BANKFRAME_CLOSED",
            "PLAYER_INTERACTION_MANAGER_FRAME_HIDE|8",
            "PLAYER_INTERACTION_MANAGER_FRAME_HIDE|0",
        ]
    );
    assert!(sent_by(&env, close).is_empty());
}

#[test]
fn the_bank_is_open_until_its_close_event_has_run() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(OPEN).unwrap();
    env.exec(
        r#"
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("BANKFRAME_CLOSED")
        frame:RegisterEvent("PLAYER_INTERACTION_MANAGER_FRAME_HIDE")
        local seen = {}
        frame:SetScript("OnEvent", function(_, event)
            seen[#seen + 1] = event == "BANKFRAME_CLOSED" and "closed" or "hide"
            seen[#seen + 1] = tostring(C_Bank.AreAnyBankTypesViewable())
        end)
        C_Bank.CloseBankFrame()
        assert(table.concat(seen, " ") == "closed true hide false hide false", table.concat(seen, " "))
        "#,
    )
    .unwrap();
}

//! The events of `C_Bank.CloseBankFrame`. Contract: docs/specs/bank-session-access.md.
#![cfg(modern_retail_api)]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
use crate::common::event_log;
use crate::common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors};
use wow_ui_sim::lua_api::WowLuaEnv;

const OPEN: &str = "A_Admin.SetBankViewableTypes({Enum.BankType.Character})";

const CLOSE_EVENTS: [&str; 3] = [
    "BANKFRAME_CLOSED",
    "PLAYER_INTERACTION_MANAGER_FRAME_HIDE|8",
    "PLAYER_INTERACTION_MANAGER_FRAME_HIDE|0",
];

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
    assert_eq!(sent_by(&env, close), CLOSE_EVENTS);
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

/// A close handler without a condition starts itself again. The call depth limit of the Lua VM
/// ends it. The error text is "stack overflow", or "error in error handling" when the limit also
/// refuses the traceback handler. That depth needs the stack size of the program.
#[test]
fn a_close_handler_without_a_condition_ends_in_a_lua_error() {
    ends_in_a_lua_error(
        r#"
        frame:RegisterEvent("BANKFRAME_CLOSED")
        frame:SetScript("OnEvent", close)
        "#,
    );
}

/// The same for a callback of a frame, which has its own dispatch. `BANKFRAME_CLOSED` is no
/// callback event, so the callback repeats another call that sends its event at once.
#[test]
fn a_close_callback_without_a_condition_ends_in_a_lua_error() {
    on_the_program_stack(|| {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            Calls = 0
            CreateFrame("Frame"):RegisterEventCallback("COMBAT_LOG_REFILTER_ENTRIES", function()
                Calls = Calls + 1
                C_CombatLog.RefilterEntries()
            end)
            C_CombatLog.RefilterEntries()
            assert(Calls > 1, Calls)
            "#,
        )
        .unwrap();
        assert_depth_error(&env);
    });
}

fn ends_in_a_lua_error(register: &'static str) {
    on_the_program_stack(move || check_close_without_a_condition(register));
}

fn on_the_program_stack(check: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(wow_ui_sim::stack::PROGRAM_STACK_BYTES)
        .spawn(check)
        .unwrap()
        .join()
        .expect("the recursion ends without a crash");
}

fn check_close_without_a_condition(register: &str) {
    let env = WowLuaEnv::new().unwrap();
    env.exec(OPEN).unwrap();
    env.exec(&format!(
        r#"
        CloseCalls = 0
        local frame = CreateFrame("Frame")
        local function close()
            CloseCalls = CloseCalls + 1
            C_Bank.CloseBankFrame()
        end
        {register}
        C_Bank.CloseBankFrame()
        assert(CloseCalls > 1, CloseCalls)
        assert(not C_Bank.AreAnyBankTypesViewable())
        "#
    ))
    .unwrap();
    assert_depth_error(&env);
}

fn assert_depth_error(env: &WowLuaEnv) {
    let errors = recorded_lua_errors(env);
    let is_depth_error = |error: &String| {
        error.contains("stack overflow") || error.contains("error in error handling")
    };
    assert!(errors.iter().any(is_depth_error), "{errors:?}");
}

#[test]
fn hiding_the_stock_bank_frame_closes_the_bank_once() {
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, _| {
        env.exec(OPEN).unwrap();
        env.exec(
            r#"
            local banker = Enum.PlayerInteractionType.Banker
            A_Admin.FireEvent("PLAYER_INTERACTION_MANAGER_FRAME_SHOW", banker)
            assert(BankFrame:IsShown())
            "#,
        )
        .unwrap();
        clear_recorded_lua_errors(env);
        let mut sent = sent_by(
            env,
            "HideUIPanel(BankFrame) assert(not BankFrame:IsShown())",
        );
        sent.retain(|event| event.starts_with("BANKFRAME") || event.contains("INTERACTION"));
        assert_eq!(sent, CLOSE_EVENTS);
        assert!(recorded_lua_errors(env).is_empty());
    });
}

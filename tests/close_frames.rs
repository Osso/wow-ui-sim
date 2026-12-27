//! Integration tests for `src/lua_api/globals/close_frames.rs`.

use crate::common::event_log;
use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

/// Events delivered by the call itself.
fn sent_by_call(env: &WowLuaEnv, code: &str) -> Vec<String> {
    event_log::install(env);
    env.exec(code).unwrap();
    event_log::take(env)
}

/// Events delivered by the call and by the timer pass that follows it.
fn sent_by_next_pass(env: &WowLuaEnv, code: &str) -> Vec<String> {
    event_log::install(env);
    env.exec(code).unwrap();
    env.process_timers().unwrap();
    event_log::take(env)
}

/// The modern clients have no global `CloseBankFrame`.
const CLOSE_BANK: &str = if cfg!(modern_retail_api) {
    "C_Bank.CloseBankFrame()"
} else {
    "CloseBankFrame()"
};

/// What `CLOSE_BANK` sends for an open bank. Mists, Era and Anniversary
/// also end the banker interaction; 12340 has no event for that. The modern clients
/// end it two times (clean room answer 346, part 3).
fn bank_close_events() -> &'static [&'static str] {
    if cfg!(any(
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    )) {
        &[
            "BANKFRAME_CLOSED",
            "PLAYER_INTERACTION_MANAGER_FRAME_HIDE|8",
        ]
    } else if cfg!(modern_retail_api) {
        &[
            "BANKFRAME_CLOSED",
            "PLAYER_INTERACTION_MANAGER_FRAME_HIDE|8",
            "PLAYER_INTERACTION_MANAGER_FRAME_HIDE|0",
        ]
    } else {
        &["BANKFRAME_CLOSED"]
    }
}

/// Clean-room VERIFIED for Retail, Forever, PTR and Mists (request 109), INFERRED for Era,
/// Anniversary and Wrath.
fn tabard_close_events(interaction: i32) -> Vec<String> {
    if cfg!(feature = "client-wrath") {
        vec!["CLOSE_TABARD_FRAME".into()]
    } else {
        vec![format!(
            "PLAYER_INTERACTION_MANAGER_FRAME_HIDE|{interaction}"
        )]
    }
}

#[test]
fn close_bank_frame_clears_flag_and_fires_bankframe_closed() {
    let env = env();
    env.state().borrow_mut().bank_frame_open = !cfg!(modern_retail_api);
    // An open bank of the modern clients is a bank type that the player can view.
    #[cfg(modern_retail_api)]
    env.exec("A_Admin.SetBankViewableTypes({Enum.BankType.Character})")
        .unwrap();
    assert_eq!(sent_by_next_pass(&env, CLOSE_BANK), bank_close_events());
    #[cfg(modern_retail_api)]
    env.exec("assert(not C_Bank.AreAnyBankTypesViewable())")
        .unwrap();
    assert!(!env.state().borrow().bank_frame_open);
}

#[test]
fn close_guild_bank_frame_fires_guild_bank_closed() {
    let env = env();
    env.state().borrow_mut().guild_bank_frame_open = true;
    assert_eq!(
        sent_by_call(&env, "CloseGuildBankFrame()"),
        ["GUILDBANKFRAME_CLOSED"]
    );
    assert!(!env.state().borrow().guild_bank_frame_open);
}

#[test]
fn close_merchant_fires_merchant_closed() {
    let env = env();
    env.state().borrow_mut().merchant_frame_open = true;
    assert_eq!(sent_by_call(&env, "CloseMerchant()"), ["MERCHANT_CLOSED"]);
    assert!(!env.state().borrow().merchant_frame_open);
}

#[test]
fn close_tabard_creation_reports_an_open_frame_once() {
    let env = env();
    assert!(sent_by_next_pass(&env, "CloseTabardCreation()").is_empty());
    assert_open_tabard_frame_closes_once(&env, 14);
}

/// Only Retail and Forever have a supplied tabard vendor.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn close_tabard_creation_reports_the_supplied_vendor_type() {
    let env = env();
    for (guild, interaction) in [(true, 14), (false, 65)] {
        env.exec(&format!(
            "A_Admin.SetTabardVendorScenario({guild}, false, 134400, 134414)"
        ))
        .unwrap();
        assert_open_tabard_frame_closes_once(&env, interaction);
    }
}

fn assert_open_tabard_frame_closes_once(env: &WowLuaEnv, interaction: i32) {
    env.state().borrow_mut().tabard_frame_open = true;
    assert_eq!(
        sent_by_next_pass(env, "CloseTabardCreation(); CloseTabardCreation()"),
        tabard_close_events(interaction)
    );
    assert!(!env.state().borrow().tabard_frame_open);
}

#[test]
#[cfg(not(modern_retail_api))]
fn close_trainer_frame_fires_trainer_closed() {
    let env = env();
    env.state().borrow_mut().trainer_frame_open = true;
    assert_eq!(
        sent_by_next_pass(&env, "CloseTrainerFrame()"),
        ["TRAINER_CLOSED"]
    );
    assert!(!env.state().borrow().trainer_frame_open);
}

#[test]
fn close_socket_info_fires_socket_info_close() {
    let env = env();
    if cfg!(feature = "client-wrath") {
        // `wrath_item_socketing` replaces the verb: it closes the open panel.
        env.exec("local r = debug.getregistry(); r.__wow_C_ItemSocketInfo_state = r.__wow_C_ItemSocketInfo_state or {}; r.__wow_C_ItemSocketInfo_state.isOpen = true").unwrap();
        assert_eq!(
            sent_by_call(&env, "CloseSocketInfo()"),
            ["SOCKET_INFO_CLOSE"]
        );
        assert!(sent_by_next_pass(&env, "CloseSocketInfo()").is_empty());
    } else if wow_ui_sim::client_profile::ACTIVE.has_legacy_item_globals() {
        env.state().borrow_mut().socket_frame_open = true;
        assert_eq!(
            sent_by_next_pass(&env, "CloseSocketInfo()"),
            ["SOCKET_INFO_CLOSE"]
        );
        assert!(!env.state().borrow().socket_frame_open);
    } else {
        env.exec("debug.getregistry().__wow_C_ItemSocketInfo_state.isOpen = true; assert(C_ItemSocketInfo.CloseSocketInfo()); assert(not debug.getregistry().__wow_C_ItemSocketInfo_state.isOpen)").unwrap();
    }
}

#[test]
fn close_loot_fires_loot_closed() {
    let env = env();
    env.state().borrow_mut().loot_frame_open = true;
    assert_eq!(sent_by_call(&env, "CloseLoot()"), ["LOOT_CLOSED"]);
    assert!(!env.state().borrow().loot_frame_open);
}

#[test]
fn close_guild_registrar_fires_petition_closed() {
    let env = env();
    env.state().borrow_mut().guild_registrar_open = true;
    assert_eq!(
        sent_by_next_pass(&env, "CloseGuildRegistrar()"),
        ["PETITION_CLOSED"]
    );
    assert!(!env.state().borrow().guild_registrar_open);
}

#[test]
#[cfg(not(modern_retail_api))]
#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
fn close_pet_stables_fires_pet_stable_closed() {
    let env = env();
    env.state().borrow_mut().pet_stables_open = true;
    assert_eq!(
        sent_by_next_pass(&env, "ClosePetStables()"),
        ["PET_STABLE_CLOSED"]
    );
    assert!(!env.state().borrow().pet_stables_open);
}

/// Mists 5.5.4 closes only while the banker interaction is active (clean-room
/// VERIFIED); the other clients follow it (INFERRED).
#[test]
fn close_already_closed_bank_frame_sends_nothing() {
    let env = env();
    assert!(sent_by_next_pass(&env, CLOSE_BANK).is_empty());
    assert!(!env.state().borrow().bank_frame_open);
}

#[cfg(modern_retail_api)]
#[test]
fn close_of_an_open_modern_bank_sends_its_three_events_once() {
    let env = env();
    env.exec("A_Admin.SetBankViewableTypes({Enum.BankType.Character})")
        .unwrap();
    let close = "C_Bank.CloseBankFrame() C_Bank.CloseBankFrame()";
    assert_eq!(sent_by_next_pass(&env, close), bank_close_events());
}

#[test]
fn close_handler_that_closes_again_gets_one_event() {
    let env = env();
    env.state().borrow_mut().merchant_frame_open = true;
    env.exec(
        r#"
        local frame = CreateFrame('Frame')
        frame:RegisterEvent('MERCHANT_CLOSED')
        frame:SetScript('OnEvent', function() CloseMerchant() end)
        "#,
    )
    .unwrap();
    assert_eq!(
        sent_by_next_pass(&env, "CloseMerchant()"),
        ["MERCHANT_CLOSED"]
    );
    assert!(sent_by_next_pass(&env, "CloseMerchant()").is_empty());
}

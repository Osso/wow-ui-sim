//! The store on the login and character select screens, and `C_WowTokenGlue`
//! (clean room answer 370), driven through the stock glue addons.

#![cfg(any(modern_retail_api, feature = "client-mists"))]

use crate::common;
use crate::common::blizzard_ui_dir;
use wow_ui_sim::c_api::c_wow_token_glue::answer_veteran_eligibility;
use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::{run_extra_update_ticks, settle_headless_startup};

const SUCCESS: i32 = 1;
const NONE_FOR_SALE: i32 = 4;

fn boot(screen: ScreenKind) -> common::LockedEnv {
    common::lock_env(move || {
        let env = WowLuaEnv::new_for_screen(screen).unwrap();
        env.set_screen_size(1024.0, 768.0);
        env.set_screen_mode(screen);
        for (name, toc_path) in discover_blizzard_addons_for_screen(&blizzard_ui_dir(), screen) {
            load_addon(&env.loader_env(), &toc_path)
                .unwrap_or_else(|error| panic!("load {name}: {error}"));
        }
        env.apply_post_load_workarounds();
        settle_headless_startup(&env);
        env
    })
}

fn assert_store_opens_without_errors(screen: ScreenKind) {
    let env = boot(screen);
    let errors_before = env.state().borrow().lua_errors.len();
    env.exec("StoreFrame_SetShown(true)").unwrap();
    run_extra_update_ticks(&env, 2);
    // Both reach the two missing names of the old glue surface.
    env.exec("C_WowTokenPublic.UpdateMarketPrice() CharacterSelect_UpdateIfUpdateIsNotPending()")
        .unwrap();
    assert!(env.eval::<bool>("return StoreFrame_IsShown()").unwrap());
    let errors = env.state().borrow().lua_errors[errors_before..].to_vec();
    assert!(errors.is_empty(), "{screen:?} store: {errors:#?}");
}

#[test]
fn store_opens_without_errors_on_login() {
    test_timeout! { assert_store_opens_without_errors(ScreenKind::Login); }
}

#[test]
fn store_opens_without_errors_on_character_select() {
    test_timeout! { assert_store_opens_without_errors(ScreenKind::CharacterSelect); }
}

const RECORD_ELIGIBILITY: &str = r#"
    eligibilityLog = {}
    local listener = CreateFrame("Frame")
    listener:RegisterEvent("TOKEN_CAN_VETERAN_BUY_UPDATE")
    listener:SetScript("OnEvent", function(_, _, ...)
        table.insert(eligibilityLog, string.format("%d %d %s %d", select('#', ...), (...),
            tostring(C_WowTokenGlue.CanVeteranBuy()), C_WowTokenGlue.GetAccountRemainingGoldAmount()))
    end)
"#;

fn token_values(env: &WowLuaEnv, table: &str) -> (i32, bool, f64) {
    env.eval(&format!(
        "local glue = {table}.C_WowTokenGlue
        return glue.GetTokenCount(), glue.CanVeteranBuy(), glue.GetAccountRemainingGoldAmount()"
    ))
    .unwrap()
}

#[test]
fn token_glue_values_follow_the_server_answer() {
    let env = WowLuaEnv::new_for_screen(ScreenKind::CharacterSelect).unwrap();
    env.set_screen_mode(ScreenKind::CharacterSelect);
    env.exec(RECORD_ELIGIBILITY).unwrap();
    assert_eq!(token_values(&env, "_G"), (0, false, 0.0));
    let values: i32 = env
        .eval("return select('#', C_WowTokenGlue.CheckVeteranTokenEligibility())")
        .unwrap();
    assert_eq!(values, 0);
    assert_eq!(env.eval::<i32>("return #eligibilityLog").unwrap(), 0);

    answer_veteran_eligibility(&env, SUCCESS, 250_000).unwrap();
    env.state().borrow_mut().wow_token.owned_token_count = 2;
    assert_eq!(token_values(&env, "_G"), (2, true, 250_000.0));
    assert_eq!(
        token_values(&env, "debug.getregistry().__secureenv"),
        (2, true, 250_000.0)
    );
    answer_veteran_eligibility(&env, NONE_FOR_SALE, 70_000).unwrap();
    assert_eq!(token_values(&env, "_G"), (2, false, 70_000.0));
    let log: String = env
        .eval("return table.concat(eligibilityLog, '|')")
        .unwrap();
    assert_eq!(log, "1 1 true 250000|1 4 false 70000");
}

#[test]
fn token_glue_is_absent_in_the_game() {
    let env = WowLuaEnv::new_for_screen(ScreenKind::CharacterSelect).unwrap();
    env.set_screen_mode(ScreenKind::CharacterSelect);
    let present =
        "return C_WowTokenGlue ~= nil, debug.getregistry().__secureenv.C_WowTokenGlue ~= nil";
    assert_eq!(env.eval::<(bool, bool)>(present).unwrap(), (true, true));
    env.set_screen_mode(ScreenKind::Game);
    assert_eq!(env.eval::<(bool, bool)>(present).unwrap(), (false, false));
}

/// Stock `ReactivateAccountDialog_OnEvent` shows a popup for each result other than success.
#[test]
fn buying_a_token_shows_no_error_on_character_select() {
    test_timeout! {
        let env = boot(ScreenKind::CharacterSelect);
        let shown = "return StaticPopup_Visible('TOKEN_ERROR_HAS_OCCURRED') ~= nil";
        env.exec("C_WowTokenPublic.BuyToken()").unwrap();
        assert!(!env.eval::<bool>(shown).unwrap());
        env.exec("ReactivateAccountDialog_OnEvent(ReactivateAccountDialog, 'TOKEN_BUY_RESULT', LE_TOKEN_RESULT_ERROR_OTHER)")
            .unwrap();
        assert!(env.eval::<bool>(shown).unwrap(), "control: an error shows the popup");
    }
}

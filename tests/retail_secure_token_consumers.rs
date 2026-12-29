#![cfg(feature = "client-retail")]

use wow_ui_sim::c_api::c_wowtoken_secure::{
    TokenAuctionDecision, TokenAuctionQuote, TokenAuctionSide,
};
use wow_ui_sim::lua_api::WowLuaEnv;

const LOAD_AUCTION_UI: &str = r#"
    local loaded, reason = C_AddOns.LoadAddOn('Blizzard_AuctionHouseUI')
    assert(loaded, reason)
"#;

const GAME_TIME: &str = "__secureenv.LE_TOKEN_REDEEM_TYPE_GAME_TIME";
const SHOW_SUB_CONFIRMATION: &str = r#"
    WowTokenRedemptionFrame_ShowDialog('WOW_TOKEN_REDEEM_CONFIRMATION_SUB')
"#;
const UPDATE_SUB_CONFIRMATION: &str = r#"
    assert(WowTokenDialog:IsShown(), 'pending confirmation is not shown')
    __secureenv.WowTokenDialog_OnEvent(WowTokenDialog, 'TOKEN_REDEEM_CONFIRM_REQUIRED',
        __secureenv.LE_TOKEN_REDEEM_TYPE_GAME_TIME)
    assert(WowTokenDialog.Button1:IsEnabled(), 'confirmation should be enabled')
"#;
const CLICK_ACCEPT: &str = r#"
    __secureenv.WowTokenDialogButton_OnClick(WowTokenDialog.Button1)
"#;
const CLICK_CANCEL: &str = r#"
    __secureenv.WowTokenDialogButton_OnClick(WowTokenDialog.Button2)
"#;
const CLICK_REDEMPTION: &str = r#"
    __secureenv.WowTokenRedemptionRedeemButton_OnClick(WowTokenRedemptionFrame.LeftDisplay.RedeemButton)
"#;

fn game_time_type(env: &WowLuaEnv) -> i32 {
    env.eval(&format!("return {GAME_TIME}")).unwrap()
}

fn supply_redemption(env: &WowLuaEnv, count: i32, pending: Option<i32>) {
    let mut state = env.state().borrow_mut();
    state.wow_token.owned_token_count = count;
    state.wow_token.secure.pending_redemption = pending;
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn cancel_redeem_clears_pending_requests(env: &WowLuaEnv) {
    let other_type = env.eval("return __secureenv.LE_TOKEN_REDEEM_TYPE_BALANCE").unwrap();
    for kind in [game_time_type(env), other_type] {
        supply_redemption(env, 3, Some(kind));
        env.exec("__secureenv.WowTokenRedemptionFrameCloseButton_OnClick(WowTokenRedemptionFrame)").unwrap();
        let state = env.state().borrow();
        assert_eq!(state.wow_token.secure.pending_redemption, None);
        assert_eq!(state.wow_token.owned_token_count, 3);
    }
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_dialog_checks_pending_redemption(env: &WowLuaEnv) {
    supply_redemption(env, 3, None);
    env.exec(SHOW_SUB_CONFIRMATION).unwrap();
    assert!(!dialog_is_shown(env));
    supply_redemption(env, 3, Some(game_time_type(env)));
    env.exec(SHOW_SUB_CONFIRMATION).unwrap();
    assert!(dialog_is_shown(env));
}
}

fn dialog_is_shown(env: &WowLuaEnv) -> bool {
    env.eval("return WowTokenDialog:IsShown()").unwrap()
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn redeem_button_starts_only_with_owned_token(env: &WowLuaEnv) {
    for (count, expected) in [(0, None), (2, Some(game_time_type(env)))] {
        supply_redemption(env, count, None);
        env.exec(CLICK_REDEMPTION).unwrap();
        let state = env.state().borrow();
        assert_eq!(state.wow_token.secure.pending_redemption, expected);
        assert_eq!(state.wow_token.owned_token_count, count);
    }
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn confirm_dialog_selects_error_or_progress_from_stock(env: &WowLuaEnv) {
    for (count, shown) in [(0, false), (2, true)] {
        supply_redemption(env, 2, Some(game_time_type(env)));
        env.exec(SHOW_SUB_CONFIRMATION).unwrap();
        env.exec(UPDATE_SUB_CONFIRMATION).unwrap();
        supply_redemption(env, count, Some(game_time_type(env)));
        env.exec(CLICK_ACCEPT).unwrap();
        assert_eq!(dialog_is_shown(env), shown);
    }
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn confirm_dialog_submits_only_matching_redemption(env: &WowLuaEnv) {
    let game_time = game_time_type(env);
    let balance = env.eval("return __secureenv.LE_TOKEN_REDEEM_TYPE_BALANCE").unwrap();
    for (kind, expected) in [(balance, None), (game_time, Some(game_time))] {
        env.exec("WowTokenDialog:Hide()").unwrap();
        supply_redemption(env, 2, Some(game_time));
        env.exec(SHOW_SUB_CONFIRMATION).unwrap();
        env.exec(UPDATE_SUB_CONFIRMATION).unwrap();
        supply_redemption(env, 2, Some(kind));
        env.exec(CLICK_ACCEPT).unwrap();
        assert_eq!(env.state().borrow().wow_token.secure.submitted_redemption, expected);
    }
}
}

const GAME_TIME_TEXT: &str = r#"
    local expectedFormat, minutes = ...
    local start = time() + minutes * 60
    local function display(seconds)
        local d = date('*t', seconds)
        return __secureenv.SecureFormatShortDate(d.day, d.month, d.year)
    end
    local expected = __secureenv[expectedFormat]:format(display(start), display(start + 30 * 86400))
    assert(__secureenv.GetGameTimeRedemptionString() == expected, 'wrong game-time dates or term')
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn game_time_description_changes_date_and_subscription_wording(env: &WowLuaEnv) {
    for (subscribed, minutes, key) in [
        (false, 2880, "TOKEN_REDEEM_GAME_TIME_EXPIRATION_FORMAT"),
        (true, 10080, "TOKEN_REDEEM_GAME_TIME_RENEWAL_FORMAT"),
    ] {
        {
            let mut state = env.state().borrow_mut();
            state.wow_token.secure.subscribed = subscribed;
            state.wow_token.secure.game_time_minutes = minutes;
        }
        env.exec(&format!("(function(...) {GAME_TIME_TEXT} end)('{key}', {minutes})")).unwrap();
    }
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn completion_dialog_warns_only_for_logout_result(env: &WowLuaEnv) {
    for logout in [false, true] {
        env.state().borrow_mut().wow_token.secure.redemption_logs_out = logout;
        env.exec("__secureenv.WowTokenDialog_OnEvent(WowTokenDialog, 'TOKEN_REDEEM_RESULT', LE_TOKEN_RESULT_SUCCESS, __secureenv.LE_TOKEN_REDEEM_TYPE_GAME_TIME)").unwrap();
        let warning: bool = env.eval(r#"return WowTokenDialog.ConfirmationDesc:IsShown()
            and WowTokenDialog.ConfirmationDesc:GetText() == __secureenv.TOKEN_YOU_WILL_BE_LOGGED_OUT"#).unwrap();
        assert_eq!(warning, logout);
    }
}
}

fn supply_quote(env: &WowLuaEnv, quote: TokenAuctionQuote) {
    let mut state = env.state().borrow_mut();
    state.wow_token.guaranteed_price = quote.price;
    state.wow_token.secure.auction_quote = Some(quote);
}

fn show_auction(env: &WowLuaEnv, side: TokenAuctionSide) {
    let event = match side {
        TokenAuctionSide::Buy => "TOKEN_BUY_CONFIRM_REQUIRED",
        TokenAuctionSide::Sell => "TOKEN_SELL_CONFIRM_REQUIRED",
    };
    env.exec(&format!(
        "__secureenv.WowTokenDialog_OnEvent(WowTokenDialog, '{event}')"
    ))
    .unwrap();
    assert!(dialog_is_shown(env));
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_auction_countdown_shows_supplied_seconds(env: &WowLuaEnv) {
    let side = TokenAuctionSide::Buy;
    env.exec(LOAD_AUCTION_UI).unwrap();
    env.exec("A_Admin.SetManualClock(0)").unwrap();
    for seconds in [7, 13] {
        supply_quote(env, TokenAuctionQuote { side, price: 3100000000, seconds_remaining: seconds });
        show_auction(env, side);
        env.exec(&format!("A_Admin.AdvanceTime(1); assert(WowTokenDialog.CautionText:IsShown()); assert(WowTokenDialog.CautionText:GetText() == __secureenv.TOKEN_PRICE_LOCK_EXPIRE:format({seconds}))")).unwrap();
        env.exec("WowTokenRedemptionFrame_ShowDialog('WOW_TOKEN_REDEEM_IN_PROGRESS'); WowTokenDialog:Hide()").unwrap();
    }
}
}

fn check_auction_decisions(env: &WowLuaEnv, side: TokenAuctionSide) {
    env.exec(LOAD_AUCTION_UI).unwrap();
    for (price, accepted) in [(3100000000, true), (2875000000, false)] {
        let quote = TokenAuctionQuote {
            side,
            price,
            seconds_remaining: 15,
        };
        supply_quote(env, quote);
        show_auction(env, side);
        env.exec(if accepted { CLICK_ACCEPT } else { CLICK_CANCEL })
            .unwrap();
        let state = env.state().borrow();
        assert_eq!(state.wow_token.secure.auction_quote, None);
        assert_eq!(
            state.wow_token.secure.auction_decision,
            Some(TokenAuctionDecision { quote, accepted })
        );
    }
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_buyout_buttons_accept_or_decline_the_locked_quote(env: &WowLuaEnv) {
    check_auction_decisions(env, TokenAuctionSide::Buy);
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_listing_buttons_accept_or_decline_the_locked_quote(env: &WowLuaEnv) {
    check_auction_decisions(env, TokenAuctionSide::Sell);
}
}

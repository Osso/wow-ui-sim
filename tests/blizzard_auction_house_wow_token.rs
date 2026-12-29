//! WoW Token surface coverage through `Blizzard_AuctionHouseUI`.

use crate::common;

#[cfg(not(feature = "client-wrath"))]
use common::auction_fixtures::{auction_root, has_legacy_auction_ui, with_auction_ui};
use common::auction_fixtures::{load_ui_for_model, with_model};
use common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors};

const ROOT: &str = "Blizzard_AuctionHouseUI";
const TOKEN_PRICE_COPPER: i64 = 200_000 * 10_000;
const GUARANTEED_PRICE_COPPER: i64 = 199_500 * 10_000;
const WOW_TOKEN_PROBE_LUA: &str = r#"
local failures = {}

local function expect(condition, message)
    if not condition then
        table.insert(failures, message)
    end
end

local commerceEnabled, pollSeconds, balanceEnabled = C_WowTokenPublic.GetCommerceSystemStatus()
local currentPrice, cachedPrice = C_WowTokenPublic.GetCurrentMarketPrice()
local guaranteedPrice = C_WowTokenPublic.GetGuaranteedPrice()

expect(commerceEnabled == true, "commerce enabled " .. tostring(commerceEnabled))
expect(pollSeconds == 45, "poll seconds " .. tostring(pollSeconds))
expect(balanceEnabled == true, "balance enabled " .. tostring(balanceEnabled))
expect(currentPrice == 2000000000, "current price " .. tostring(currentPrice))
expect(cachedPrice == 2000000000, "cached price " .. tostring(cachedPrice))
expect(guaranteedPrice == 1995000000, "guaranteed price " .. tostring(guaranteedPrice))

return table.concat(failures, "\n")
"#;

#[test]
fn auction_house_wow_token_public_reads_seeded_state() {
    common::with_perf_lock(|| {
        common::with_timeout(240, || {
            with_model(|env| {
                clear_recorded_lua_errors(env);
                seed_wow_token_state(env);
                load_ui_for_model(env);

                let failures: String = env
                    .eval(WOW_TOKEN_PROBE_LUA)
                    .expect("AuctionHouse WoW Token probe should run");
                assert!(
                    failures.is_empty(),
                    "`{ROOT}` WoW Token failures:\n{failures}"
                );

                let errors = recorded_lua_errors(env);
                assert!(
                    errors.is_empty(),
                    "`{ROOT}` WoW Token probe emitted Lua errors:\n{}",
                    errors.join("\n")
                );
            });
        });
    });
}

/// `Blizzard_AuctionHouseWoWTokenFrame.lua:89-112`: success prints the "won" line and
/// requests the token count; an unnamed error shows the database error.
/// Era and Anniversary have the same handler in `Blizzard_AuctionUI.lua`. Wrath has no token code.
#[cfg(not(feature = "client-wrath"))]
const BUY_RESULT_LUA: &str = r#"
local chat, errors, counts = {}, {}, 0
local oldChat, oldErrors, oldUpdate = DEFAULT_CHAT_FRAME, UIErrorsFrame, C_WowTokenPublic.UpdateTokenCount
DEFAULT_CHAT_FRAME = { AddMessage = function(_, text) table.insert(chat, text) end }
UIErrorsFrame = { AddMessage = function(_, text) table.insert(errors, text) end }
C_WowTokenPublic.UpdateTokenCount = function() counts = counts + 1 end
C_WowTokenPublic.BuyToken()
local won = ERR_AUCTION_WON_S:format((C_Item.GetItemInfo(122270)))
local success = #chat == 1 and chat[1] == won and #errors == 0 and counts == 1
BrowseWowTokenResults_OnEvent(BrowseWowTokenResults or AuctionHouseFrame.WoWTokenResults, "TOKEN_BUY_RESULT", LE_TOKEN_RESULT_ERROR_OTHER)
local control = #chat == 1 and errors[1] == ERR_AUCTION_DATABASE_ERROR and counts == 1
DEFAULT_CHAT_FRAME, UIErrorsFrame, C_WowTokenPublic.UpdateTokenCount = oldChat, oldErrors, oldUpdate
return success, control
"#;

#[cfg(not(feature = "client-wrath"))]
fn assert_buy_results(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    clear_recorded_lua_errors(env);
    let results: (bool, bool) = env.eval(BUY_RESULT_LUA).unwrap();
    assert_eq!(results, (true, true), "{:?}", recorded_lua_errors(env));
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn auction_house_reports_a_bought_token_as_won() {
    common::with_perf_lock(|| {
        common::with_timeout(240, || {
            if has_legacy_auction_ui() {
                with_auction_ui(|env| {
                    let load = format!("assert(C_AddOns.LoadAddOn('{}'))", auction_root());
                    env.exec(&load).unwrap();
                    assert_buy_results(env);
                });
            } else {
                with_model(|env| {
                    load_ui_for_model(env);
                    assert_buy_results(env);
                });
            }
        });
    });
}

fn seed_wow_token_state(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    state.wow_token.commerce_enabled = true;
    state.wow_token.poll_seconds = 45;
    state.wow_token.balance_enabled = true;
    state.wow_token.current_market_price = TOKEN_PRICE_COPPER;
    state.wow_token.guaranteed_price = GUARANTEED_PRICE_COPPER;
}

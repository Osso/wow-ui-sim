//! Post-item coverage for `Blizzard_AuctionHouseUI`.
//!
//! Wrath, Era and Anniversary have the older `Blizzard_AuctionUI`: see
//! `classic_auction_house`.
#![cfg(any(modern_retail_api, feature = "client-mists"))]

use crate::common;

use common::auction_fixtures::{load_ui_for_model, with_model};
use common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors};
use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

const ROOT: &str = "Blizzard_AuctionHouseUI";
const POST_ITEM_PROBE_LUA: &str = r#"
local failures = {}

local function expect(condition, message)
    if not condition then
        table.insert(failures, message)
    end
end

local itemID = 14342
local itemLocation = ItemLocation:CreateFromBagAndSlot(0, 1)
local duration = 2
local quantity = 1
local bid = 1000
local buyout = 2000

A_Admin.ClearOwnedAuctions()
A_Admin.ClearBags()
A_Admin.AddBagItem(0, 1, itemID, 1)
A_Admin.SetMoney(1000000)

local beforeOwned = C_AuctionHouse.GetNumOwnedAuctions()
local beforeMoney = GetMoney()
local deposit = C_AuctionHouse.CalculateItemDeposit(itemLocation, duration, quantity)

local createdCount = 0
local createdAuctionID = nil
local ownedUpdatedCount = 0

EventRegistry:RegisterFrameEventAndCallback("AUCTION_HOUSE_AUCTION_CREATED", function(_, auctionID)
    createdCount = createdCount + 1
    createdAuctionID = auctionID
end)
EventRegistry:RegisterFrameEventAndCallback("OWNED_AUCTIONS_UPDATED", function()
    ownedUpdatedCount = ownedUpdatedCount + 1
end)

local needsConfirmation = C_AuctionHouse.PostItem(itemLocation, duration, quantity, bid, buyout)
local afterOwned = C_AuctionHouse.GetNumOwnedAuctions()
local afterMoney = GetMoney()
local row = C_AuctionHouse.GetOwnedAuctionInfo(afterOwned)

expect(needsConfirmation == false, "PostItem must not request confirmation for this fixture")
expect(not C_Container.GetContainerItemID(0, 1), "escrowed item remains in source slot")
expect(afterOwned == beforeOwned + 1, "owned count " .. tostring(afterOwned))
expect(createdCount == 1, "created event count " .. tostring(createdCount))
expect(ownedUpdatedCount == 1, "owned updated event count " .. tostring(ownedUpdatedCount))
expect(afterMoney == beforeMoney - deposit,
       "money after post " .. tostring(afterMoney) .. " deposit " .. tostring(deposit))

expect(type(row) == "table", "owned row must be a table")
if type(row) == "table" then
    expect(row.auctionID == createdAuctionID, "row auctionID")
    expect(row.itemKey.itemID == itemID, "row itemID")
    expect(row.quantity == quantity, "row quantity")
    expect(row.bidAmount == bid, "row bid")
    expect(row.buyoutAmount == buyout, "row buyout")
end

return table.concat(failures, "\n")
"#;

#[test]
fn auction_house_post_item_adds_owned_row_fires_events_and_deducts_deposit() {
    common::with_perf_lock(|| {
        common::with_timeout(90, || {
            if ACTIVE == ClientProfile::Retail {
                check_post_item(&open_original_auction_house());
            } else {
                with_model(|env| {
                    load_ui_for_model(env);
                    check_post_item(env);
                });
            }
        })
    });
}

fn open_original_auction_house() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env.exec("ShowAuctionHouseFrame(); assert(AuctionHouseFrame:IsVisible())")
        .unwrap();
    env
}

fn check_post_item(env: &WowLuaEnv) {
    clear_recorded_lua_errors(env);
    let failures: String = env.eval(POST_ITEM_PROBE_LUA).unwrap();
    assert!(
        failures.is_empty(),
        "`{ROOT}` post-item failures:\n{failures}"
    );
    let errors = recorded_lua_errors(env);
    assert!(
        errors.is_empty(),
        "`{ROOT}` post-item Lua errors:\n{}",
        errors.join("\n")
    );
}

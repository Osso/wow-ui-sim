//! Classic profiles retain the legacy supplied-row policy. Retail and Forever
//! remove canceled supplied rows without modeling remote settlement.
//!
//! Wrath, Era and Anniversary have the older `Blizzard_AuctionUI` and no `C_AuctionHouse`:
//! see `classic_auction_house`.
#![cfg(any(modern_retail_api, feature = "client-mists"))]
#![cfg(not(feature = "client-wowforever"))]

use crate::common;

use common::auction_fixtures::{load_ui_for_model, with_model};
use common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors};

const ROOT: &str = "Blizzard_AuctionHouseUI";
const CANCEL_AUCTION_PROBE_LUA: &str = r#"
local failures = {}

local function expect(condition, message)
    if not condition then
        table.insert(failures, message)
    end
end

local auctionID = 9876
local itemID = 14342
local itemLevel = 70
local quantity = 1
local bidAmount = 10000
local buyoutAmount = 50000
local status = 0
local timeLeft = 3
local timeLeftSeconds = 12 * 60 * 60

A_Admin.ClearOwnedAuctions()
A_Admin.AddOwnedAuction(
    auctionID,
    itemID,
    itemLevel,
    quantity,
    bidAmount,
    buyoutAmount,
    status,
    timeLeft,
    timeLeftSeconds
)
A_Admin.SetMoney(1000000)

local beforeMoney = GetMoney()
local cancelCost = C_AuctionHouse.GetCancelCost(auctionID)
local canceledCount = 0
local canceledPayload = nil
local ownedUpdatedCount = 0

local listener = CreateFrame("Frame")
listener:RegisterEvent("AUCTION_CANCELED")
listener:RegisterEvent("OWNED_AUCTIONS_UPDATED")
listener:SetScript("OnEvent", function(_, eventName, payload)
    if eventName == "AUCTION_CANCELED" then
        canceledCount = canceledCount + 1
        canceledPayload = payload
    elseif eventName == "OWNED_AUCTIONS_UPDATED" then
        ownedUpdatedCount = ownedUpdatedCount + 1
    end
end)

C_AuctionHouse.CancelAuction(auctionID)

local afterMoney = GetMoney()
local row = C_AuctionHouse.GetOwnedAuctionInfo(1)
local expectedRefund = bidAmount - cancelCost

expect(canceledCount == 1, "cancel event count " .. tostring(canceledCount))
expect(canceledPayload == auctionID, "cancel payload " .. tostring(canceledPayload))
expect(ownedUpdatedCount == 1, "owned updated count " .. tostring(ownedUpdatedCount))
if %s then
    expect(afterMoney == beforeMoney, "remote settlement changed local money")
    expect(row == nil, "canceled auction still present")
else
    expect(afterMoney == beforeMoney + expectedRefund, "legacy refund")
    expect(type(row) == "table" and row.auctionID == auctionID and row.status == 1, "legacy row")
end

return table.concat(failures, "\n")
"#;

#[test]
fn auction_house_cancel_auction_updates_owned_rows_and_fires_events() {
    common::with_perf_lock(|| {
        common::with_timeout(240, || {
            with_model(|env| {
                clear_recorded_lua_errors(env);
                load_ui_for_model(env);

                let script = CANCEL_AUCTION_PROBE_LUA.replace(
                    "%s",
                    if cfg!(feature = "retail-12-1-5") {
                        "true"
                    } else {
                        "false"
                    },
                );
                let failures: String = env
                    .eval(&script)
                    .expect("AuctionHouse cancel-auction probe should run");
                assert!(
                    failures.is_empty(),
                    "`{ROOT}` cancel-auction failures:\n{failures}"
                );

                let errors = recorded_lua_errors(env);
                assert!(
                    errors.is_empty(),
                    "`{ROOT}` cancel-auction probe emitted Lua errors:\n{}",
                    errors.join("\n")
                );
            });
        });
    });
}

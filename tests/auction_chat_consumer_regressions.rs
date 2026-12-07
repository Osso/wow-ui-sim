//! Original browse and chat controls on Retail and Forever.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(script: &str) {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(1600.0, 1200.0);
    env.state().borrow_mut().addon_base_paths = vec![crate::common::blizzard_ui_dir()];
    env.state().borrow_mut().populate_shipped_scenario();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::settle_headless_startup(&env);
    env.exec(script).unwrap();
}

const HELPERS: &str = r#"
local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
A_Admin.SetManualClock(100)
local function tick()
    for i = 1, 3 do A_Admin.AdvanceTime(.3) end
end
local function find(pred)
    local f = EnumerateFrames()
    while f do
        if f:IsVisible() and pred(f) then return f end
        f = EnumerateFrames(f)
    end
end
"#;

const BROWSE: &str = r#"
A_Admin.ClearAuctionBrowseResults()
A_Admin.ClearAuctionItemSearchResults()
A_Admin.AddAuctionBrowseResult(1728,29,price1,1,false,7001)
A_Admin.AddAuctionBrowseResult(2840,1,price2,8,true,7002)
A_Admin.AddAuctionBrowseResult(221125,610,price3,1,false,7003)
ShowAuctionHouseFrame()
AuctionHouseFrame.SearchBar.SearchButton:Click()
tick()
local root = AuctionHouseFrame.BrowseResultsFrame
assert(root:IsVisible() and #root.browseResults == 3)
"#;

#[test]
fn original_price_header_sorts_both_directions() {
    for (prices, descending, ascending) in [
        ("2500,200,9000", "9000,2500,200", "200,2500,9000"),
        ("100,9000,3500", "9000,3500,100", "100,3500,9000"),
    ] {
        replay(&format!(
            "{HELPERS}\nlocal price1,price2,price3={prices}\n{BROWSE}\nlocal descending,ascending='{descending}','{ascending}'\n{PRICE}"
        ));
    }
}

const PRICE: &str = r#"
local header = find(function(f)
    return f.owner == root and f.sortOrder == Enum.AuctionHouseSortOrder.Price and f:IsObjectType('Button')
end)
assert(header and header:IsEnabled())
local function check(rows, expected)
    local actual = {}
    for i, row in ipairs(rows) do actual[i] = row.minPrice end
    actual = table.concat(actual, ',')
    assert(actual == expected, 'browse price order: '..actual..' expected '..expected)
end
header:Click()
tick()
check(root.browseResults, descending)
check(C_AuctionHouse.GetBrowseResults(), descending)
header:Click()
tick()
check(root.browseResults, ascending)
check(C_AuctionHouse.GetBrowseResults(), ascending)
"#;

#[test]
fn original_favorite_button_enables_and_filters_search() {
    for item in [1728, 2840] {
        replay(&format!(
            "{HELPERS}\nlocal price1,price2,price3=2500,200,9000\n{BROWSE}\nlocal item={item}\n{FAVORITES}"
        ));
    }
}

const FAVORITES: &str = r#"
local function favoriteButton()
    return find(function(f)
        return f.itemKey and f.itemKey.itemID == item and f.IsFavorite
            and f.NormalTexture and f:IsObjectType('Button')
    end)
end
local b = favoriteButton()
local search = AuctionHouseFrame.SearchBar.FavoritesSearchButton
assert(b and b:IsEnabled() and b:IsInteractionAvailable())
assert(not search:IsEnabled() and not C_AuctionHouse.HasFavorites())
b:Click()
tick()
assert(C_AuctionHouse.IsFavoriteItem(b.itemKey), 'favorite membership not stored')
assert(search:IsEnabled() and C_AuctionHouse.HasFavorites(), 'favorites search disabled')
search:Click()
tick()
local function check(rows)
    assert(#rows == 1 and rows[1].itemKey.itemID == item, 'favorites-only results')
end
check(root.browseResults)
check(C_AuctionHouse.GetBrowseResults())
b = favoriteButton()
assert(b and b:IsEnabled() and b:IsFavorite())
b:Click()
tick()
assert(not C_AuctionHouse.HasFavorites() and not search:IsEnabled(), 'last favorite not removed')
AuctionHouseFrame.SearchBar.SearchButton:Click()
tick()
assert(#root.browseResults == 3 and #C_AuctionHouse.GetBrowseResults() == 3, 'normal browse did not restore catalog')
"#;

#[test]
fn original_channel_unsubscribe_survives_refresh() {
    for (removed, retained) in [
        ("Audit Expedition", "Audit Outriders"),
        ("Audit Outriders", "Audit Expedition"),
    ] {
        replay(&format!(
            "{HELPERS}\nlocal removed,retained='{removed}','{retained}'\n{CHANNELS}"
        ));
    }
}

const CHANNELS: &str = r#"
JoinChannelByName('Audit Expedition')
JoinChannelByName('Audit Outriders')
ChatFrame1:AddChannel('Audit Expedition')
ChatFrame1:AddChannel('Audit Outriders')
ShowUIPanel(ChatConfigFrame)
ChatConfigFrame.ChatTabManager:UpdateSelection(1)
tick()
ChatConfigCategoryFrameButton3:Click()
tick()
assert(ChatConfigChannelSettings:IsVisible())
local function checkbox(name)
    for i, c in ipairs(CHAT_CONFIG_CHANNEL_LIST) do
        if c.channelName == name then
            return find(function(f)
                return f:GetObjectType() == 'CheckButton' and f:GetID() == i and f.func == c.func
            end)
        end
    end
end
local b = checkbox(removed)
assert(b and b:IsEnabled() and b:GetChecked() and checkbox(retained):GetChecked())
b:Click()
tick()
assert(not b:GetChecked())
A_Admin.FireEvent('UPDATE_CHAT_WINDOWS')
tick()
ChatConfigChannelSettings_UpdateCheckboxes()
assert(not checkbox(removed):GetChecked(), 'removed subscription restored by refresh')
assert(checkbox(retained):GetChecked(), 'unrelated subscription lost')
local subscriptions = {GetChatWindowChannels(1)}
local seen = {}
for i = 1, #subscriptions, 2 do seen[subscriptions[i]] = true end
assert(not seen[removed] and seen[retained])
assert(GetChannelName(removed) > 0, 'window unsubscribe left joined channel')
checkbox(removed):Click()
tick()
A_Admin.FireEvent('UPDATE_CHAT_WINDOWS')
tick()
ChatConfigChannelSettings_UpdateCheckboxes()
assert(checkbox(removed):GetChecked() and checkbox(retained):GetChecked(), 'subscription could not be restored')
"#;

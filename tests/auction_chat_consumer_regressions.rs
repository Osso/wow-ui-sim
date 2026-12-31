//! Original browse and chat controls on Retail and Forever.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn game_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(1600.0, 1200.0);
    env.state().borrow_mut().addon_base_paths = vec![crate::common::blizzard_ui_dir()];
    env.state().borrow_mut().populate_shipped_scenario();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::settle_headless_startup(&env);
    env
}

/// Run `script` on its own copy of the loaded game UI.
fn replay(script: &str) {
    crate::common::grouped_fixture::with_env(
        "auction_chat_consumer_regressions::game",
        game_env,
        |env| env.exec(script).unwrap(),
    );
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
A_Admin.AddAuctionBrowseResult(19168,29,price1,1,false,7001)
A_Admin.AddAuctionBrowseResult(2840,1,price2,8,true,7002)
A_Admin.AddAuctionBrowseResult(2852,610,price3,1,false,7003)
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
    for item in [19168, 2840] {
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

#[test]
fn original_level_filter_applies_both_bounds() {
    replay(&format!(
        "{HELPERS}\nlocal price1,price2,price3=2500,200,9000\n{BROWSE}\n{LEVEL_RANGE}"
    ));
}

const LEVEL_RANGE: &str = r#"
local bar = AuctionHouseFrame.SearchBar
local function check(minimum, maximum, expected)
    bar.FilterButton:OpenMenu(); tick()
    local input = assert(find(function(f)
        return f.MinLevel and f.MaxLevel and f.levelRangeChangedCallback
    end))
    input.MinLevel:SetText(minimum); input.MaxLevel:SetText(maximum); tick()
    bar.FilterButton:CloseMenu(); tick()
    bar.SearchButton:Click(); tick()
    local function ids(rows)
        local ids = {}
        for _, row in ipairs(rows) do ids[#ids+1] = row.itemKey.itemID end
        table.sort(ids)
        return table.concat(ids, ',')
    end
    assert(ids(C_AuctionHouse.GetBrowseResults()) == expected, 'API range '..minimum..'-'..maximum..': '..ids(C_AuctionHouse.GetBrowseResults()))
    assert(ids(root.browseResults) == expected, 'visible level range')
end
-- Copper Bar needs no level, so a lower bound of 1 excludes it.
check('1', '10', '2852')
check('20', '80', '19168')
check('', '', '2840,2852,19168')
"#;

#[test]
fn original_buyout_header_sorts_individual_listings() {
    for (prices, descending, ascending) in [
        ("2100,200,9000", "103,101,102", "102,101,103"),
        ("100,9000,3500", "102,103,101", "101,103,102"),
    ] {
        replay(&format!(
            "{HELPERS}\nlocal prices={{{prices}}}\nlocal descending,ascending='{descending}','{ascending}'\n{ITEM_BUYOUT}"
        ));
    }
}

const ITEM_BUYOUT: &str = r#"
A_Admin.ClearAuctionBrowseResults(); A_Admin.ClearAuctionItemSearchResults()
A_Admin.AddAuctionBrowseResult(19168,29,200,3,false,7001)
for i, price in ipairs(prices) do
    A_Admin.AddAuctionItemSearchResult(19168,29,100+i,1,price-10,price-5,price,1,1800,'Seller'..i)
end
ShowAuctionHouseFrame(); AuctionHouseFrame.SearchBar.SearchButton:Click(); tick()
local row = assert(C_AuctionHouse.GetBrowseResults()[1])
AuctionHouseFrame.BrowseResultsFrame:OnBrowseResultSelected(row); tick()
local root = AuctionHouseFrame.ItemBuyFrame
assert(root:IsVisible())
AuctionHouseFrame:QueryItem(root:GetSearchContext(), row.itemKey); tick()
local header = assert(find(function(f)
    return f.owner == root and f.sortOrder == Enum.AuctionHouseSortOrder.Buyout and f:IsObjectType('Button')
end))
assert(header:IsEnabled())
local function check(expected)
    local ids = {}
    assert(C_AuctionHouse.GetNumItemSearchResults(row.itemKey) == 3)
    for i=1,3 do
        local v = C_AuctionHouse.GetItemSearchResultInfo(row.itemKey,i)
        ids[i] = v.auctionID
        assert(v.buyoutAmount == prices[v.auctionID-100], 'listing identity changed')
    end
    assert(table.concat(ids, ',') == expected, 'buyout order: '..table.concat(ids, ',')..' expected '..expected)
    local visible = {}
    for _, frame in root.ItemList.ScrollBox:EnumerateFrames() do
        if frame:IsVisible() and frame.rowData then
            visible[frame:GetElementData()] = frame.rowData.auctionID
        end
    end
    assert(table.concat(visible, ',') == expected, 'visible buyout order')
end
header:Click(); tick(); check(descending)
header:Click(); tick(); check(ascending)
"#;

#[test]
fn original_first_craft_label_clears_on_success() {
    replay(&format!(
        "{HELPERS}\n{RECIPE_ROWS}\nlocal forever={}\n{FIRST_CRAFT}",
        cfg!(feature = "client-wowforever")
    ));
}

const RECIPE_ROWS: &str = include_str!("fixtures/recipe_list_rows.lua");

const FIRST_CRAFT: &str = r#"
A_Admin.ClearBags()
A_Admin.AddBagItem(0,4,2840,28)
A_Admin.AddBagItem(0,5,2835,28)
if forever then OpenProfessionUIToSkillLine(164)
else
    ToggleProfessionsBook(); PrimaryProfession1SpellButtonBottom:Click()
    -- The page opens with the newest expansion line; these recipes are Classic ones.
    ProfessionsFrame:SetProfessionInfo(C_TradeSkillUI.GetProfessionInfoBySkillLineID(2477))
end
tick(); tick()
local page = ProfessionsFrame.CraftingPage
local form = page.SchematicForm
assert(page:IsVisible())
local samples = {{2662,'Copper Chain Pants',2840,2852,4}, {2660,'Rough Sharpening Stone',2835,2862,1}}
local function selectRecipe(sample)
    assert(recipeListRows(sample[2])[1], 'missing recipe row '..sample[2]):Click(); tick()
    assert(form:GetRecipeInfo().recipeID == sample[1])
end
local function first(sample, expected)
    assert(C_TradeSkillUI.IsRecipeFirstCraft(sample[1]) == expected, 'first craft state '..sample[1])
    assert(C_TradeSkillUI.GetRecipeInfo(sample[1]).firstCraft == expected)
    assert(form.FirstCraftBonus:IsVisible() == expected, 'first craft label '..sample[1])
end
for _, sample in ipairs(samples) do
    selectRecipe(sample); first(sample, true)
    form.FirstCraftBonus:GetScript('OnEnter')(form.FirstCraftBonus)
    assert(GameTooltip:IsVisible()); GameTooltip:Hide()
    assert(page.CreateButton:IsEnabled())
    page.CreateButton:Click(); A_Admin.AdvanceTime(5); tick()
    assert(C_Item.GetItemCount(sample[3]) == 28 - sample[5])
    assert(C_Item.GetItemCount(sample[4]) == 1)
    first(sample, false)
end
for _, sample in ipairs(samples) do selectRecipe(sample); first(sample, false) end
"#;

#[test]
fn original_category_filter_weapons() {
    category_filter("weapon", 19168);
}

#[test]
fn original_category_filter_armor() {
    category_filter("armor", 2852);
}

fn category_filter(category: &str, item: i32) {
    replay(&format!(
        "{HELPERS}\nlocal price1,price2,price3=2500,200,9000\n{BROWSE}\nlocal category,item='{category}',{item}\n{CATEGORY}"
    ));
}

const CATEGORY: &str = r#"
local panel = AuctionHouseFrame
local function button()
    return assert(find(function(b)
        return b.type == 'category' and b.Text and b.Text:GetText()
            and b.Text:GetText():lower():find(category, 1, true) and b:IsObjectType('Button')
    end))
end
local function check(rows, expected)
    local ids = {}
    for _, row in ipairs(rows) do ids[#ids+1] = row.itemKey.itemID end
    table.sort(ids)
    local actual = table.concat(ids, ',')
    assert(actual == expected, category..' browse IDs: '..actual..' expected '..expected)
end
assert(button():IsEnabled()); button():Click(); tick()
assert(panel:GetCategoriesList():GetSelectedCategory() == button().categoryIndex)
panel.SearchBar.SearchButton:Click(); tick()
check(C_AuctionHouse.GetBrowseResults(), tostring(item))
check(root.browseResults, tostring(item))
button():Click(); tick()
assert(panel:GetCategoriesList():GetSelectedCategory() == nil)
panel.SearchBar.SearchButton:Click(); tick()
check(C_AuctionHouse.GetBrowseResults(), '2840,2852,19168')
check(root.browseResults, '2840,2852,19168')
"#;

#[test]
fn original_first_craft_filter_pants() {
    first_craft_filter(
        2662,
        "Copper Chain Pants",
        2840,
        2852,
        4,
        2660,
        "Rough Sharpening Stone",
    );
}

#[test]
fn original_first_craft_filter_stone() {
    first_craft_filter(
        2660,
        "Rough Sharpening Stone",
        2835,
        2862,
        1,
        2662,
        "Copper Chain Pants",
    );
}

fn first_craft_filter(
    recipe: i32,
    name: &str,
    reagent: i32,
    output: i32,
    cost: i32,
    other: i32,
    other_name: &str,
) {
    replay(&format!(
        "{HELPERS}\n{RECIPE_ROWS}\nlocal forever={}\nlocal recipe,name,reagent,output,cost,other,otherName={recipe},'{name}',{reagent},{output},{cost},{other},'{other_name}'\n{FIRST_CRAFT_FILTER}",
        cfg!(feature = "client-wowforever")
    ));
}

/// The stock window of Mining shows its smelting recipes and none of Blacksmithing.
#[cfg(feature = "client-wowforever")]
#[test]
fn the_mining_window_shows_smelting_recipes() {
    replay(&format!(
        r#"{HELPERS}
{RECIPE_ROWS}
OpenProfessionUIToSkillLine(186)
tick(); tick()
assert(ProfessionsFrame.CraftingPage:IsVisible())
assert(recipeListRows('Smelt Copper')[1], 'Smelt Copper')
assert(not recipeListRows('Rough Sharpening Stone')[1], 'a recipe of Blacksmithing')
OpenProfessionUIToSkillLine(164)
tick(); tick()
assert(recipeListRows('Rough Sharpening Stone')[1], 'Rough Sharpening Stone')
assert(not recipeListRows('Smelt Copper')[1], 'a recipe of Mining')
"#
    ));
}

const FIRST_CRAFT_FILTER: &str = r#"
A_Admin.ClearBags(); A_Admin.AddBagItem(0,4,reagent,28)
if forever then OpenProfessionUIToSkillLine(164)
else
    ToggleProfessionsBook(); PrimaryProfession1SpellButtonBottom:Click()
    -- The page opens with the newest expansion line; these recipes are Classic ones.
    ProfessionsFrame:SetProfessionInfo(C_TradeSkillUI.GetProfessionInfoBySkillLineID(2477))
end
tick(); tick()
local page = ProfessionsFrame.CraftingPage
local list = page.RecipeList
assert(page:IsVisible())
local function row(label)
    return recipeListRows(label)[1]
end
local function check(completedVisible)
    local seen = {}
    for _, id in ipairs(C_TradeSkillUI.GetFilteredRecipeIDs()) do seen[id] = true end
    assert((seen[recipe] == true) == completedVisible, 'first-craft filtered ID '..recipe)
    assert(seen[other] and row(otherName), 'eligible recipe disappeared')
    assert((row(name) ~= nil) == completedVisible, 'first-craft visible row '..recipe)
end
check(true)
assert(row(name)):Click(); tick()
assert(page.SchematicForm:GetRecipeInfo().recipeID == recipe and page.CreateButton:IsEnabled())
page.CreateButton:Click(); A_Admin.AdvanceTime(5); tick()
assert(C_Item.GetItemCount(reagent) == 28-cost and C_Item.GetItemCount(output) == 1)
assert(not C_TradeSkillUI.IsRecipeFirstCraft(recipe) and C_TradeSkillUI.IsRecipeFirstCraft(other))
check(true)
local function toggle(expected)
    if list.FilterDropdown:IsMenuOpen() then list.FilterDropdown:CloseMenu() end
    list.FilterDropdown:OpenMenu(); tick()
    local checkbox = find(function(f)
        return f.fontString and f.fontString:GetText() == PROFESSION_RECIPES_IS_FIRST_CRAFT
            and f.GetElementDescription and f:IsObjectType('Button')
    end)
    if forever then
        assert(not checkbox, 'Camelot filter menu must not publish First Craft Bonus')
        list.FilterDropdown:CloseMenu()
        C_TradeSkillUI.SetOnlyShowFirstCraftRecipes(expected)
    else
        assert(checkbox and checkbox:IsEnabled() and checkbox:GetElementDescription():IsSelected() == not expected)
        checkbox:Click()
    end
    tick(); tick()
    if list.FilterDropdown:IsMenuOpen() then list.FilterDropdown:CloseMenu() end
    assert(C_TradeSkillUI.GetOnlyShowFirstCraftRecipes() == expected)
end
toggle(true); check(false)
toggle(false); check(true)
"#;

#[test]
fn original_stance_hover_first_aura() {
    if cfg!(feature = "client-wowforever") {
        stance_hover(1, 643, "Devotion Aura", "Rank 3");
    } else {
        stance_hover(1, 465, "Devotion Aura", "");
    }
}

#[test]
fn original_stance_hover_second_aura() {
    if cfg!(feature = "client-wowforever") {
        stance_hover(2, 7294, "Retribution Aura", "Rank 1");
    } else {
        stance_hover(2, 32223, "Crusader Aura", "");
    }
}

fn stance_hover(slot: i32, id: i32, name: &str, rank: &str) {
    replay(&format!(
        "{HELPERS}\nlocal slot,id,name,rank={slot},{id},'{name}','{rank}'\n{STANCE_HOVER}"
    ));
}

const STANCE_HOVER: &str = r#"
A_Admin.SetPlayerLevel(22); A_Admin.SetPlayerClass(2)
local button = assert(_G['StanceButton'..slot]); tick()
assert(button:IsVisible())
local _, _, _, actual = GetShapeshiftFormInfo(slot)
assert(actual == id, 'unexpected form ID '..tostring(actual))
local function hover(enhanced)
    SetCVar('UberTooltips', enhanced and '1' or '0'); tick()
    assert(GetCVarBool('UberTooltips') == enhanced)
    GameTooltip:Hide(); A_Admin.SetMouseOverFrame(button)
    button:GetScript('OnEnter')(button, true)
    assert(GameTooltip:IsVisible() and GameTooltip:IsOwned(button))
    assert(GameTooltipTextLeft1:GetText() == name)
end
hover(true)
assert(GameTooltip:NumLines() > 1, 'stance tooltip missing spell lines '..id)
local description = C_Spell.GetSpellDescription(id)
assert(description and description ~= '', 'missing spell catalog description '..id)
local found = false
for i = 2, GameTooltip:NumLines() do
    if _G['GameTooltipTextLeft'..i]:GetText() == description then found = true end
end
assert(found, 'stance tooltip missing description '..id)
if rank ~= '' then assert(GameTooltipTextRight1:GetText() == rank, 'missing aura rank '..id) end
hover(false)
assert(GameTooltip:NumLines() == 1, 'compact stance tooltip has extra lines '..id)
if rank ~= '' then assert(GameTooltipTextRight1:GetText() == rank, 'missing compact aura rank '..id) end
"#;

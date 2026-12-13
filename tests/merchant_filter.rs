#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common::blizzard_addon_harness::{blizzard_ui_dir, new_blizzard_addon_env};
use wow_ui_sim::loader::{
    discover_all_blizzard_addons, discover_blizzard_startup_addons_for_screen, load_startup_addon,
    register_load_with_addons,
};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::MerchantCostRecord;
use wow_ui_sim::screen::ScreenKind;

fn merchant_game_env() -> WowLuaEnv {
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    register_load_with_addons(&env.loader_env(), &discover_all_blizzard_addons(&ui));
    let startup = discover_blizzard_startup_addons_for_screen(&ui, ScreenKind::Game);
    for addon in startup {
        let loaded = env.state().borrow().addons.iter().any(|entry| {
            entry.folder_name == addon.name && entry.is_loaded_in_environment(entry.use_secure_env)
        });
        if !loaded {
            load_startup_addon(&env.loader_env(), &addon.toc_path, addon.kind, None)
                .unwrap_or_else(|error| panic!("load startup {}: {error}", addon.name));
        }
        if addon.name == "Blizzard_EnvironmentCleanup" {
            env.restore_post_cleanup_globals();
        }
    }
    env.sync_string_metatable_to_global_string();
    env
}

fn supply_merchant_offers(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    sim.merchant_items = vec![6948, 1728];
    sim.merchant_item_refundable.insert(1, true);
    sim.merchant_offer_costs.insert(
        0,
        MerchantCostRecord {
            price: 123,
            ..MerchantCostRecord::default()
        },
    );
    sim.merchant_offer_costs.insert(
        1,
        MerchantCostRecord {
            price: 456,
            ..MerchantCostRecord::default()
        },
    );
    sim.merchant_frame_open = true;
    sim.player.present = true;
}

#[test]
fn original_merchant_dropdown_filters_admin_supplied_offers() {
    let env = merchant_game_env();
    env.exec("A_Admin.SetMerchantItems({ 6948, 1728 })")
        .expect("host supplies distinct merchant offers");
    env.exec(
        r##"
        MerchantFrame.selectedTab = 1
        MerchantFrame.lastTab = 1
        MerchantFrame.page = 1
        SetMerchantFilter(LE_LOOT_FILTER_ALL)
        MerchantFrame:Show()
        MerchantFrame.FilterDropdown:Show()
        MerchantFrame.FilterDropdown:GenerateMenu()
        MerchantFrame.FilterDropdown:OpenMenu()
        local selected
        for _, child in ipairs({Menu.GetManager():GetOpenMenu():GetChildren()}) do
            if child.fontString and child.fontString:GetText() == ITEM_BIND_ON_EQUIP then
                selected = child
            end
        end
        assert(selected, "selected Blizzard merchant menu includes the BoE filter")
        selected:Click()
        assert(GetMerchantNumItems() == 1)
        assert(GetMerchantItemID(1) == 1728 and GetMerchantItemID(2) == nil)
        "##,
    )
    .expect("selected Blizzard merchant consumer should filter supplied offers");
}

#[test]
fn merchant_dropdown_filters_rendered_rows_by_boe() {
    let env = merchant_game_env();
    supply_merchant_offers(&env);
    env.exec(
        r##"
        MerchantFrame.selectedTab = 1
        MerchantFrame.lastTab = 1
        MerchantFrame.page = 1
        SetMerchantFilter(LE_LOOT_FILTER_BOE)
        assert(select("#", ResetSetMerchantFilter()) == 0)
        assert(GetMerchantFilter() == LE_LOOT_FILTER_CLASS)
        SetMerchantFilter(LE_LOOT_FILTER_ALL)
        MerchantFrame_Update()
        assert(GetMerchantNumItems() == 2, "all filter must show both supplied offers")
        assert(MerchantItem1Name:GetText() == "Hearthstone")
        assert(MerchantItem1ItemButton.price == 123)
        assert(MerchantItem1ItemButton.link == GetMerchantItemLink(1))
        assert(MerchantItem1ItemButton.link:find("|Hitem:6948:", 1, true))
        assert(MerchantItem2Name:GetText() == "Teebu's Blazing Longsword")
        assert(MerchantItem2ItemButton.price == 456)
        assert(MerchantItem2ItemButton.link == GetMerchantItemLink(2))
        assert(MerchantItem2ItemButton.link:find("|Hitem:1728:", 1, true))
        assert(C_MerchantFrame.IsMerchantItemRefundable(1) == false)
        MerchantFrame.FilterDropdown:Show()
        MerchantFrame.FilterDropdown:GenerateMenu()
        MerchantFrame.FilterDropdown:OpenMenu()
        local menu = Menu.GetManager():GetOpenMenu()
        assert(menu, "original merchant filter menu must open")
        local selected
        for _, child in ipairs({menu:GetChildren()}) do
            local text = child.fontString and child.fontString:GetText()
            if text == ITEM_BIND_ON_EQUIP then selected = child end
        end
        assert(selected, "original merchant menu must include the BoE filter")
        selected:Click()
        assert(GetMerchantFilter() == LE_LOOT_FILTER_BOE, "dropdown must select BoE")
        assert(GetMerchantNumItems() == 1, "BoE filter must reduce the visible row count")
        assert(C_MerchantFrame.GetItemInfo(1).name == "Teebu's Blazing Longsword")
        assert(C_MerchantFrame.GetItemInfo(1).price == 456)
        assert(GetMerchantItemID(1) == 1728)
        assert(GetMerchantItemLink(1):find("|Hitem:1728:", 1, true))
        assert(C_MerchantFrame.IsMerchantItemRefundable(1) == true)
        assert(MerchantItem1Name:GetText() == "Teebu's Blazing Longsword")
        assert(MerchantItem1ItemButton.name == "Teebu's Blazing Longsword")
        assert(MerchantItem1ItemButton.price == 456)
        assert(MerchantItem1ItemButton.link == GetMerchantItemLink(1))
        "##,
    )
    .expect("original merchant dropdown must render the selected filtered offer");
}

const RETAIL_FILTERED_HOVER_LUA: &str = r##"
        A_Admin.SetMoney(100000)
        A_Admin.SetMerchantItems({ 6948, 1728 })
        A_Admin.SetMerchantOfferCost(1, 1, { { 6948, 1 } })
        A_Admin.SetMerchantOfferCost(2, 99999999, { { 159, 1 } })
        A_Admin.OpenMerchant()
        MerchantFrame.FilterDropdown:GenerateMenu()
        MerchantFrame.FilterDropdown:OpenMenu()
        local menu = Menu.GetManager():GetOpenMenu()
        local selected
        for _, child in ipairs({menu:GetChildren()}) do
            if child.fontString and child.fontString:GetText() == ITEM_BIND_ON_EQUIP then
                selected = child
            end
        end
        assert(selected, "dropdown includes the BoE filter")
        selected:Click()
        assert(GetMerchantNumItems() == 1 and GetMerchantItemID(1) == 1728)
        assert(MerchantItem1Name:GetText() == "Teebu's Blazing Longsword")
        local itemButton = MerchantItem1ItemButton
        assert(itemButton:IsVisible() and itemButton:GetID() == 1)
        GameTooltip:Hide()
        GameTooltip:ClearHandlerInfo()
        GameTooltip:ClearLines()
        A_Admin.SetMouseOverFrame(itemButton)
        assert(itemButton:GetScript("OnEnter"))(itemButton, true)
        local itemData = assert(GameTooltip:GetPrimaryTooltipData())
        assert(itemData.id == 1728, "item hover must name the visible offer")
        assert(GameTooltip:GetLeftLine(1):GetText() == "Teebu's Blazing Longsword")
        local costButton = MerchantItem1AltCurrencyFrameItem1
        assert(costButton:IsShown(), "extended-cost button must be rendered")
        assert(costButton.index == 1 and costButton.index == itemButton:GetID(),
            "cost button index is the visible item row")
        GameTooltip:Hide()
        GameTooltip:ClearHandlerInfo()
        GameTooltip:ClearLines()
        A_Admin.SetMouseOverFrame(costButton)
        assert(SmallDenominationTemplate_OnEnter)(costButton)
        local costData = assert(GameTooltip:GetPrimaryTooltipData())
        assert(costData.id == 159, "cost hover must name the visible offer cost")
        assert(CanAffordMerchantItem(1) == false)
        local cost = C_TooltipInfo.GetMerchantCostItem(1, 1)
        assert(cost and cost.id == 159)
        "##;

/// Retail: after the real dropdown, the rendered item button's hover
/// (`MerchantItemButton_OnEnter` → `GameTooltip:SetMerchantItem`) and
/// the rendered cost button's hover
/// (`SmallDenominationTemplate_OnEnter` →
/// `GameTooltip:SetMerchantCostItem(self.index, self.item)`) agree on
/// the filtered visible row: item 1728 at index 1, cost item 159.
#[cfg(feature = "client-retail")]
#[test]
fn retail_filtered_hover_agrees_with_cost() {
    let env = merchant_game_env();
    env.exec(RETAIL_FILTERED_HOVER_LUA)
        .expect("rendered item and cost hovers must agree on the filtered row");
}

#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn scalar_crafting_qualities_use_same_records_as_quality_info() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        local trade = C_TradeSkillUI
        local function supply(kind, id, quality)
            A_Admin.SetCraftingQualityRecord(kind, id, nil, '{"quality":'..quality..'}')
        end
        supply('crafted', 2852, 2)
        supply('crafted', 2862, 3)
        supply('reagent', 2835, 1)
        supply('reagent', 2840, 2)
        assert(trade.GetItemCraftedQualityByItemInfo(2852) == 2)
        assert(trade.GetItemCraftedQualityByItemInfo('item:2862') == 3)
        assert(trade.GetItemReagentQualityByItemInfo('item:2835') == 1)
        assert(trade.GetItemReagentQualityByItemInfo(2840) == 2)
        assert(trade.GetItemReagentQualityByItemInfo(2852) == nil)
        A_Admin.SetCraftingQualityRecord('recipe', 2660, 3, '{"quality":3}')
        A_Admin.SetCraftingQualityRecord('recipe', 2660, 1, '{"quality":1}')
        A_Admin.SetCraftingQualityRecord('recipe', 2662, 2, '{"quality":2}')
        local first = trade.GetQualitiesForRecipe(2660)
        local second = trade.GetQualitiesForRecipe(2662)
        assert(#first == 2 and first[1] == 1 and first[2] == 3)
        assert(#second == 1 and second[1] == 2)
        assert(trade.GetQualitiesForRecipe(999999) == nil)
    "#).unwrap();
}

// PRESERVATION: the pinned item display invokes the scalar query but scopes its
// returned local inside an `if`, so the displayed text cannot prove the rank.
#[test]
fn original_auction_item_display_accepts_two_quality_annotated_reagents() {
    let env = crate::common::panel_fixtures::setup_env();
    env.exec(r#"
        assert(C_AddOns.LoadAddOn('Blizzard_AuctionHouseUI'))
        local display = AuctionHouseFrame.ItemBuyFrame.ItemDisplay
        A_Admin.SetCraftingQualityRecord('reagent', 2835, nil, '{"quality":1}')
        A_Admin.SetCraftingQualityRecord('reagent', 2840, nil, '{"quality":2}')
        for _, item in ipairs({2835,2840}) do
            assert(display:SetItem(item))
            assert(display:GetItemID() == item)
            local name = C_Item.GetItemInfo(item)
            assert(display.Name:GetText():find(name, 1, true))
        end
        assert(C_TradeSkillUI.GetItemReagentQualityByItemInfo(2835) == 1)
        assert(C_TradeSkillUI.GetItemReagentQualityByItemInfo(2840) == 2)
    "#).unwrap();
}

#[test]
fn recipe_profession_membership_tracks_unlearn_and_relearn() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        local trade = C_TradeSkillUI
        assert(trade.GetProfessionInfoBySkillLineID(164).professionID == 164)
        assert(trade.GetProfessionInfoBySkillLineID(186).professionID == 186)
        assert(trade.IsRecipeProfessionLearned(2660))
        assert(trade.IsRecipeProfessionLearned(2662))
        assert(not trade.IsRecipeProfessionLearned(999999))
        A_Admin.UnlearnProfession(164)
        assert(not trade.IsRecipeProfessionLearned(2660))
        assert(not trade.IsRecipeProfessionLearned(2662))
        A_Admin.RelearnProfession(164)
        assert(trade.IsRecipeProfessionLearned(2660))
        assert(trade.IsRecipeProfessionLearned(2662))
    "#).unwrap();
}

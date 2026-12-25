#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn scalar_crafting_qualities_use_same_records_as_quality_info() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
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
    "#,
    )
    .unwrap();
}

// PRESERVATION: the pinned item display invokes the scalar query but scopes its
// returned local inside an `if`, so the displayed text cannot prove the rank.
#[test]
fn original_auction_item_display_accepts_two_quality_annotated_reagents() {
    let env = crate::common::panel_fixtures::setup_env();
    env.exec(
        r#"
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
    "#,
    )
    .unwrap();
}

#[test]
fn recipe_profession_membership_tracks_unlearn_and_relearn() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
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
    "#,
    )
    .unwrap();
}

#[test]
fn ranked_recipe_spells_distinguish_supplied_ranks() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetClientCatalog('{"rankedRecipeSpells":{"2660":1,"2662":2}}')
        assert(C_Spell.GetSpellSkillLineAbilityRank(2660) == 1)
        assert(C_Spell.GetSpellSkillLineAbilityRank(2662) == 2)
        assert(C_Spell.GetSpellSkillLineAbilityRank(25) == nil)
    "#,
    )
    .unwrap();
}

#[test]
fn original_recipe_alert_projects_profession_and_rank() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    env.exec(RECIPE_ALERT).unwrap();
}

const RECIPE_ALERT: &str = r#"
        local source = debug.getinfo(NewRecipeLearnedAlertFrame_SetUp, 'S').source
        assert(source:gsub('\\', '/'):find('Mainline/AlertFrameSystems.lua', 1, true), source)
        A_Admin.SetClientCatalog('{"rankedRecipeSpells":{"2660":1,"2662":2}}')
        local alert = CreateFrame('Frame')
        alert.Title = alert:CreateFontString()
        alert.Name = alert:CreateFontString()
        alert.Icon = alert:CreateTexture()
        assert(NewRecipeLearnedAlertFrame_SetUp(alert,2660))
        -- Forever has another expansion line than Retail.
        local line, lineName = 2477, 'Classic Blacksmithing'
        if WOW_PROJECT_ID ~= WOW_PROJECT_MAINLINE then line, lineName = 2938, 'Blacksmithing' end
        assert(alert.Title:GetText() == NEW_RECIPE_LEARNED_TITLE and alert.skillLineID == line)
        assert(alert.Name:GetText():find(C_Spell.GetSpellName(2660),1,true))
        assert(NewRecipeLearnedAlertFrame_SetUp(alert,2662))
        assert(alert.Title:GetText() == UPGRADED_RECIPE_LEARNED_TITLE and alert.tradeSkillID == 164)
        assert(alert.Name:GetText():find(C_Spell.GetSpellName(2662),1,true))
        assert(not NewRecipeLearnedAlertFrame_SetUp(alert,999999))
        local id, name, parent = C_TradeSkillUI.GetTradeSkillLineForRecipe(2660)
        assert(id == line and name == lineName and parent == 164)
        A_Admin.SetSpellTradeSkillLink(2660,'|Henchant:2660|h[Stone]|h')
        A_Admin.SetSpellTradeSkillLink(2662,'|Henchant:2662|h[Pants]|h')
        assert(C_TradeSkillUI.GetRecipeLink(2660) == '|Henchant:2660|h[Stone]|h')
        assert(C_TradeSkillUI.GetRecipeLink(2662) == '|Henchant:2662|h[Pants]|h')
        assert(C_TradeSkillUI.GetRecipeLink(999999) == nil)
"#;

#[cfg(feature = "client-retail")]
#[test]
fn original_tracked_recipe_click_inserts_link() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_ObjectiveTracker"],
        &[],
        |env, loaded| {
            assert!(
                loaded
                    .iter()
                    .any(|name| name == "Blizzard_ObjectiveTracker")
            );
            env.exec(RECIPE_TRACKER_CLICK).unwrap();
        },
    );
}

#[cfg(feature = "client-retail")]
const RECIPE_TRACKER_CLICK: &str = r#"
            local edit = CreateFrame('EditBox', nil, UIParent)
            ACTIVE_CHAT_EDIT_BOX = edit
            SetModifiedClick('CHATLINK','SHIFT')
            A_Admin.SetShiftKeyDown(true)
            local links = {{2660,'|Henchant:2660|h[Stone]|h'}, {2662,'|Henchant:2662|h[Pants]|h'}}
            for _, row in ipairs(links) do
                A_Admin.SetSpellTradeSkillLink(row[1],row[2])
                edit:SetText('')
                ProfessionsRecipeTrackerMixin:OnBlockHeaderClick({id=row[1]},'LeftButton')
                assert(edit:GetText() == row[2],edit:GetText())
            end
            ACTIVE_CHAT_EDIT_BOX = nil
            A_Admin.SetShiftKeyDown(false)
"#;

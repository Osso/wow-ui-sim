#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn original_recipe_row_refreshes_after_two_stock_changes() {
    let env = game_env();
    env.exec(
        "A_Admin.SetManualClock(100); A_Admin.ClearBags(); A_Admin.AddBagItem(0, 4, 2840, 28)",
    )
    .unwrap();
    if cfg!(feature = "client-retail") {
        env.exec(OPEN_RETAIL).unwrap();
    } else {
        env.exec("OpenProfessionUIToSkillLine(164)").unwrap();
    }
    env.exec(include_str!("fixtures/recipe_list_rows.lua"))
        .unwrap();
    env.exec(CRAFTING).unwrap();
}

fn game_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(1600.0, 1200.0);
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env
}

/// The page opens with the newest expansion line; these recipes are Classic ones.
const OPEN_RETAIL: &str = r#"
    ToggleProfessionsBook(); PrimaryProfession1SpellButtonBottom:Click()
    ProfessionsFrame:SetProfessionInfo(C_TradeSkillUI.GetProfessionInfoBySkillLineID(2477))
"#;

const CRAFTING: &str = r#"
    A_Admin.AdvanceTime(0.5)
    local page = ProfessionsFrame.CraftingPage
    assert(page:IsVisible())
    page:SelectRecipe(C_TradeSkillUI.GetRecipeInfo(2662))
    assert(page.SchematicForm:GetRecipeInfo().recipeID == 2662, 'Copper Chain Pants not selected')
    local function assertCount(count)
        local expected = ('[%d]'):format(count)
        assert(C_TradeSkillUI.GetCraftableCount(2662) == count)
        assert(page.CreateAllButton:IsVisible() and page.CreateAllButton:GetText():find(expected, 1, true), 'bulk control expected '..expected)
        local row = assert(recipeListRows('Copper Chain Pants')[1], 'visible Copper Chain Pants row missing')
        assert(row.Count:IsVisible() and row.Count:GetText():find(expected, 1, true),
            'recipe row expected '..expected..', got '..tostring(row.Count:GetText()))
    end
    assertCount(7)
    for _, sample in ipairs({{4, 1}, {20, 5}}) do
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 4, 2840, sample[1])
        A_Admin.FireEvent('BAG_UPDATE_DELAYED')
        A_Admin.AdvanceTime(0.1)
        assertCount(sample[2])
    end
"#;

fn have_materials_filter(item_id: i32, count: i32, pants: i32, stone: i32) {
    let env = game_env();
    env.exec(&format!("auditItem = {item_id}; auditCount = {count}; auditPants = {pants}; auditStone = {stone}; auditForever = {}", cfg!(feature = "client-wowforever"))).unwrap();
    env.exec(include_str!("fixtures/recipe_list_rows.lua"))
        .unwrap();
    env.exec(include_str!("fixtures/ui_fix_50_have_materials.lua"))
        .unwrap();
}

#[test]
fn original_have_materials_filter_empty_bags() {
    have_materials_filter(0, 0, 0, 0);
}

#[test]
fn original_have_materials_filter_copper_bars() {
    have_materials_filter(2840, 28, 7, 0);
}

#[test]
fn original_have_materials_filter_rough_stones() {
    have_materials_filter(2835, 20, 0, 20);
}

fn open_blacksmithing() -> WowLuaEnv {
    let env = game_env();
    env.exec(
        "A_Admin.SetManualClock(100); A_Admin.ClearBags(); A_Admin.AddBagItem(0, 4, 2840, 28)",
    )
    .unwrap();
    if cfg!(feature = "client-retail") {
        env.exec(OPEN_RETAIL).unwrap();
    } else {
        env.exec("OpenProfessionUIToSkillLine(164)").unwrap();
    }
    env.exec(include_str!("fixtures/recipe_list_rows.lua"))
        .unwrap();
    env.exec(include_str!("fixtures/forever_fix_37_professions.lua"))
        .unwrap();
    env
}

#[test]
fn original_favorite_button_refreshes_recipe_list() {
    let env = open_blacksmithing();
    env.exec(include_str!("fixtures/forever_fix_37_favorites.lua"))
        .unwrap();
}

#[test]
fn original_slot_menu_filters_recipe_outputs() {
    let env = open_blacksmithing();
    env.exec(include_str!("fixtures/forever_fix_37_slots.lua"))
        .unwrap();
}

#[test]
fn original_recipe_row_follows_the_learned_state() {
    let env = open_blacksmithing();
    let forever = cfg!(feature = "client-wowforever");
    env.exec(&format!("auditForever = {forever}")).unwrap();
    env.exec(LEARNED_STATE).unwrap();
}

const LEARNED_STATE: &str = r#"
    C_TradeSkillUI.SetShowUnlearned(true)
    A_Admin.AdvanceTime(0.5)
    local learned = {}
    local listener = CreateFrame('Frame')
    listener:RegisterEvent('NEW_RECIPE_LEARNED')
    listener:SetScript('OnEvent', function(_, _, recipeID) table.insert(learned, recipeID) end)
    local function assertLearned(expected)
        A_Admin.AdvanceTime(0.1)
        assert(C_TradeSkillUI.GetRecipeInfo(2662).learned == expected)
        local row = recipeListRows('Copper Chain Pants')[1]
        if not expected and auditForever then
            -- The Camelot file turns ShowUnlearned off again at each build of the list.
            assert(row == nil, 'an unlearned recipe is not in the list')
            return
        end
        assert(row, 'the row is visible')
        assert(row.learned == expected, 'learned state of the row: ' .. tostring(row.learned))
    end
    assertLearned(true)
    A_Admin.LearnRecipe(2662)
    A_Admin.UnlearnRecipe(2662)
    assertLearned(false)
    assert(#learned == 0, 'a known recipe is not learned again')
    A_Admin.LearnRecipe(2662)
    assertLearned(true)
    assert(#learned == 1 and learned[1] == 2662)
"#;

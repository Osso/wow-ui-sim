#![cfg(feature = "client-mists")]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::cast_completion::tick_casting;

const COPPER_BAR: u32 = 2840;
const COPPER_ORE: u32 = 2770;

/// Mining is open and the bags have `ore` Copper Ore.
fn smelting_env(ore: i32) -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    env.state().borrow_mut().lua_errors.clear();
    env.state().borrow_mut().bag_items.clear();
    env.exec(&format!(
        r#"
        A_Admin.AddBagItem(0, 1, {COPPER_ORE}, {ore})
        CastSpellByID(2656)
        assert(GetTradeSkillLine() == "Mining", GetTradeSkillLine())
        function rowOf(name)
            for index = 1, GetNumTradeSkills() do
                if GetTradeSkillInfo(index) == name then return index end
            end
            error("no row " .. name)
        end
        chat = {{}}
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("CHAT_MSG_LOOT")
        watcher:RegisterEvent("CHAT_MSG_SKILL")
        watcher:SetScript("OnEvent", function(_, _, text) table.insert(chat, text) end)
        TradeSkillFrame_SetSelection(rowOf("Smelt Copper"))
        TradeSkillFrame_Update()
        "#
    ))
    .expect("Mining window");
    env
}

fn finish_cast(env: &WowLuaEnv) {
    env.exec("A_Admin.AdvanceTime(3)").expect("advance time");
    tick_casting(env);
}

fn carried(env: &WowLuaEnv, item_id: u32) -> i32 {
    let sim = env.state().borrow();
    let stacks = sim.bag_items.values();
    let stacks = stacks.filter(|stack| stack.item_id == item_id);
    stacks.map(|stack| stack.stack_count).sum()
}

fn assert_no_lua_errors(env: &WowLuaEnv) {
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "Lua errors: {errors:?}");
}

/// Create All makes one bar for each cast, and the box counts down.
#[test]
fn create_all_repeats_the_cast_until_the_ore_is_gone() {
    let env = smelting_env(3);
    env.exec(
        r#"
        TradeSkillCreateAllButton:Click()
        assert(UnitCastingInfo("player") == "Smelt Copper", "the cast runs")
        assert(GetTradeskillRepeatCount() == 3, GetTradeskillRepeatCount())
        "#,
    )
    .expect("create all");
    for made in 0..3 {
        assert_eq!(carried(&env, COPPER_BAR), made);
        assert_eq!(carried(&env, COPPER_ORE), 3 - made);
        let left: i32 = env.eval("return TradeSkillInputBox:GetNumber()").unwrap();
        assert_eq!(left, 3 - made);
        finish_cast(&env);
    }
    assert_eq!(carried(&env, COPPER_BAR), 3);
    env.exec(
        r#"
        assert(not UnitCastingInfo("player"), "no cast is left")
        assert(GetTradeskillRepeatCount() == 1)
        assert(#chat == 3, #chat)
        assert(chat[1]:find("^You create: .*%[Copper Bar%]"), chat[1])
        "#,
    )
    .expect("after the last cast");
    assert_no_lua_errors(&env);
}

#[test]
fn a_stopped_cast_ends_the_request_and_keeps_the_ore() {
    let env = smelting_env(3);
    env.exec("DoTradeSkill(rowOf('Smelt Copper'), 3)").unwrap();
    finish_cast(&env);
    env.exec("SpellStopCasting()").unwrap();
    finish_cast(&env);
    assert_eq!(carried(&env, COPPER_BAR), 1);
    assert_eq!(carried(&env, COPPER_ORE), 2);
    assert_no_lua_errors(&env);
}

#[test]
fn stopping_the_repeat_finishes_the_current_item() {
    let env = smelting_env(3);
    env.exec("DoTradeSkill(rowOf('Smelt Copper'), 3) StopTradeSkillRepeat()")
        .unwrap();
    finish_cast(&env);
    finish_cast(&env);
    assert_eq!(carried(&env, COPPER_BAR), 1);
    assert_no_lua_errors(&env);
}

/// An orange recipe prints the new rank after the item.
#[test]
fn an_orange_recipe_prints_the_item_and_the_new_rank() {
    let env = smelting_env(1);
    env.exec(
        r#"
        A_Admin.AddBagItem(0, 2, 2775, 1)
        DoTradeSkill(rowOf("Smelt Silver"))
        "#,
    )
    .unwrap();
    finish_cast(&env);
    env.exec(
        r#"
        assert(#chat == 2, #chat)
        assert(chat[1]:find("[Silver Bar]", 1, true), chat[1])
        assert(chat[2] == "Your skill in Mining has increased to 91.", chat[2])
        assert(select(2, GetTradeSkillLine()) == 91)
        "#,
    )
    .expect("skill line");
    assert_no_lua_errors(&env);
}

/// The menu of `Mists/Blizzard_TradeSkillUI.lua:105-129` reads an entry, then turns it on or off.
#[test]
fn a_filter_entry_selects_its_group_and_a_second_click_shows_all() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    env.state().borrow_mut().lua_errors.clear();
    env.exec(
        r#"
        CastSpellByID(2018)
        local all = GetNumTradeSkills()
        local first = GetTradeSkillSubClasses()
        assert(GetTradeSkillSubClassFilter(1) ~= 1, "no entry is on")
        SetTradeSkillSubClassFilter(1, 1, 1)
        assert(GetTradeSkillSubClassFilter(1) == 1 and GetTradeSkillSubClassFilter(2) ~= 1)
        assert(GetTradeSkillInfo(1) == first and GetNumTradeSkills() < all)
        SetTradeSkillSubClassFilter(1, 0, 1)
        assert(GetTradeSkillSubClassFilter(1) ~= 1)
        assert(GetNumTradeSkills() == all, GetNumTradeSkills())
        "#,
    )
    .expect("filter entries");
    assert_no_lua_errors(&env);
}

/// The search box passes the numbers of "15-20" as strings.
#[test]
fn a_level_search_filters_by_item_level() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    env.state().borrow_mut().lua_errors.clear();
    env.exec(
        r#"
        CastSpellByID(2018)
        local all = GetNumTradeSkills()
        SetTradeSkillItemLevelFilter("15", "20")
        local some = GetNumTradeSkills()
        assert(some > 0 and some < all, some)
        SetTradeSkillItemLevelFilter("0", "0")
        assert(GetNumTradeSkills() == all)
        "#,
    )
    .expect("level search");
    assert_no_lua_errors(&env);
}

/// Twenty known recipes of the first Blacksmithing tier under seven item
/// subclass headers, from the Mists client tables.
#[test]
fn trade_skill_window_lists_the_current_tier_under_headers() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    env.state().borrow_mut().lua_errors.clear();
    env.exec(
        r#"
        CastSpellByID(2018)
        assert(TradeSkillFrame:IsVisible(), "trade skill window opens")
        assert(not (CraftFrame and CraftFrame:IsVisible()), "no craft window")
        local line, rank, maxRank = GetTradeSkillLine()
        assert(line == "Blacksmithing" and rank == 80 and maxRank == 150, line)
        assert(GetNumTradeSkills() == 27, GetNumTradeSkills())
        local name, kind = GetTradeSkillInfo(1)
        assert(name == "Axe" and kind == "header", name)
        assert(GetTradeSkillInfo(2) == "Copper Battle Axe")
        for index = 1, GetNumTradeSkills() do
            assert(not GetTradeSkillInfo(index):find("Ghost Iron"), "Pandaria recipe")
        end
        TradeSkillCollapseAllButton:Click()
        assert(GetNumTradeSkills() == 7, "headers only")
        TradeSkillCollapseAllButton:Click()
        SetTradeSkillItemNameFilter("sharpening")
        -- The client table has both stones under "Other".
        assert(GetNumTradeSkills() == 3, "one header and two recipes")
        assert(GetTradeSkillInfo(1) == "Other")
        SetTradeSkillItemNameFilter("")
        assert(GetNumTradeSkills() == 27)
    "#,
    )
    .expect("trade skill window");
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "Lua errors: {errors:?}");
}

/// The two checkboxes of the filter menu (`Mists/Blizzard_TradeSkillUI.lua:135-142`)
/// toggle through their getters. At rank 80 six of the twenty recipes are grey.
#[test]
fn filter_menu_hides_grey_recipes_and_recipes_without_materials() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    env.state().borrow_mut().lua_errors.clear();
    env.exec(
        r#"
        CastSpellByID(2018)
        local function recipes()
            local shown, grey = 0, 0
            for index = 1, GetNumTradeSkills() do
                local _, kind = GetTradeSkillInfo(index)
                if kind ~= "header" then shown = shown + 1 end
                if kind == "trivial" then grey = grey + 1 end
            end
            return shown, grey
        end
        local function expect(shown, grey)
            local gotShown, gotGrey = recipes()
            assert(gotShown == shown and gotGrey == grey, gotShown .. "/" .. gotGrey)
        end
        expect(20, 6)
        assert(GetOnlyShowSkillUps() == false and GetOnlyShowMakeable() == false)
        TradeSkillOnlyShowSkillUps(not GetOnlyShowSkillUps())
        assert(GetOnlyShowSkillUps() == true)
        expect(14, 0)
        TradeSkillOnlyShowSkillUps(not GetOnlyShowSkillUps())
        expect(20, 6)
        TradeSkillOnlyShowMakeable(not GetOnlyShowMakeable())
        assert(GetOnlyShowMakeable() == true)
        expect(0, 0)
        TradeSkillOnlyShowMakeable(not GetOnlyShowMakeable())
        expect(20, 6)
        assert(IsTradeSkillLinked() == false)
        assert(GetTradeSkillListLink():find("[Blacksmithing]", 1, true))
    "#,
    )
    .expect("trade skill filter menu");
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "Lua errors: {errors:?}");
}

/// `Mists/Blizzard_TradeSkillUI.lua:676` and `.xml:126` pass the row of the window.
#[test]
fn trade_skill_tooltips_show_the_product_and_its_reagents() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    env.exec(
        r#"
        CastSpellByID(2018)
        TradeSkillFrame_SetSelection(2)
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetTradeSkillItem(TradeSkillFrame.selectedSkill)
        assert(GameTooltipTextLeft1:GetText() == "Copper Battle Axe")
        GameTooltip:SetTradeSkillItem(TradeSkillFrame.selectedSkill, 1)
        local reagent = GetTradeSkillReagentInfo(2, 1)
        assert(reagent and GameTooltipTextLeft1:GetText() == reagent, reagent)
    "#,
    )
    .expect("trade skill tooltips");
}

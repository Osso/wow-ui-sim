//! Tests for professions: GetProfessions, GetProfessionInfo, C_TradeSkillUI.

use crate::common;

use crate::professions_api_helpers::env;
use wow_ui_sim::lua_api::globals::profession_data::skill_lines::LineRank;

/// Retail and PTR open a profession with the line of one expansion.
const HAS_EXPANSION_WINDOW: bool = cfg!(any(feature = "client-retail", feature = "client-ptr"));
/// These clients have lines for expansions; their rank limit is 100.
const MODERN: bool = HAS_EXPANSION_WINDOW || cfg!(feature = "client-wowforever");

/// The line of Copper Chain Pants and its name.
const PANTS_LINE: (i32, &str) = if HAS_EXPANSION_WINDOW {
    (2477, "Classic Blacksmithing")
} else if MODERN {
    (2938, "Blacksmithing")
} else {
    (164, "Blacksmithing")
};

/// The newest Blacksmithing line of the client.
const NEWEST_LINE: i32 = if HAS_EXPANSION_WINDOW {
    2907
} else {
    PANTS_LINE.0
};

// ============================================================================
// GetProfessions / GetProfessionInfo
// ============================================================================

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn trade_skill_show_reaches_only_current_event_listeners() {
    let env = env();
    let hits: String = env
        .eval(
            r#"
            local frames, hits = {}, {}
            for i = 1, 10 do
                local frame = CreateFrame('Frame')
                frames[i] = frame
                frame:RegisterEvent('TRADE_SKILL_SHOW')
                frame:SetScript('OnEvent', function() hits[#hits + 1] = i end)
            end
            for i = 1, 7 do
                frames[i]:UnregisterEvent('TRADE_SKILL_SHOW')
                assert(not frames[i]:IsEventRegistered('TRADE_SKILL_SHOW'))
            end
            frames[3]:RegisterEvent('TRADE_SKILL_SHOW')
            assert(C_TradeSkillUI.OpenTradeSkill(164))
            table.sort(hits)
            return table.concat(hits, ',')
            "#,
        )
        .unwrap();
    assert_eq!(hits, "3,8,9,10");
}

#[test]
fn test_get_professions_returns_two_indices() {
    let env = env();
    let (p1, p2): (i32, i32) = env
        .eval("local a, b = GetProfessions(); return a, b")
        .unwrap();
    assert_eq!(p1, 1);
    assert_eq!(p2, 2);
}

#[test]
fn test_get_professions_no_secondary() {
    let env = env();
    let is_nil: bool = env
        .eval("local _, _, a, b, c = GetProfessions(); return a == nil and b == nil and c == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn test_profession_info_blacksmithing() {
    let env = env();
    let (name, skill, max_skill): (String, i32, i32) = env
        .eval("local n, _, s, m = GetProfessionInfo(1); return n, s, m")
        .unwrap();
    assert_eq!(name, "Blacksmithing");
    assert_eq!(skill, 80);
    assert_eq!(max_skill, if MODERN { 100 } else { 150 });
}

#[cfg(trade_skill_ui_api)]
#[test]
fn trade_skill_profession_inventory_slots_are_available() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local blacksmithingSlots = C_TradeSkillUI.GetProfessionSlots(1)
            if #blacksmithingSlots ~= 3 or blacksmithingSlots[1] ~= 20 or blacksmithingSlots[3] ~= 22 then
                return "blacksmithing_slots"
            end

            local miningSlots = C_TradeSkillUI.GetProfessionSlots(6)
            if #miningSlots ~= 3 or miningSlots[1] ~= 23 or miningSlots[3] ~= 25 then
                return "mining_slots"
            end

            local allSlots = C_TradeSkillUI.GetProfessionInventorySlots()
            if #allSlots ~= 9 or allSlots[1] ~= 20 or allSlots[9] ~= 28 then
                return "all_slots"
            end

            if C_TradeSkillUI.GetProfessionByInventorySlot(20) ~= 1 then
                return "slot_20_profession"
            end
            if C_TradeSkillUI.GetProfessionByInventorySlot(24) ~= 6 then
                return "slot_24_profession"
            end
            if C_TradeSkillUI.GetProfessionByInventorySlot(99) ~= nil then
                return "unknown_slot"
            end

            return "ok"
            "#,
        )
        .unwrap();

    assert_eq!(result, "ok");
}

#[cfg(all(modern_retail_api, not(feature = "client-wowforever")))]
#[test]
fn the_stock_display_shows_the_concentration_of_the_expansion() {
    let env = crate::common::panel_fixtures::started_panel_env();
    env.exec(
        r#"
        assert(C_AddOns.LoadAddOn("Blizzard_Professions"))
        A_Admin.SetCurrencyQuantityObservation('{"currencyId":3162,"quantity":640,"maxQuantity":1000,"quantityEarnedThisWeek":0,"maxWeeklyQuantity":0,"totalEarned":0,"useTotalEarnedForMaxQty":false}')
        local display = ProfessionsFrame.CraftingPage.ConcentrationDisplay
        display:ShowProfessionConcentration({ professionID = 2907 })
        assert(display:IsShown() and display.currencyType == 3162)
        assert(C_CurrencyInfo.GetCurrencyInfo(3161).quantity == 1000)
        assert(display.Amount:GetText():find("640", 1, true), display.Amount:GetText())
        display:ShowProfessionConcentration({ professionID = 2477 })
        assert(not display:IsShown())
        "#,
    )
    .unwrap();
}

#[cfg(trade_skill_ui_api)]
#[test]
fn trade_skill_concentration_currency_is_disabled_when_unsupported() {
    let env = env();
    let concentration_currency_id: i32 = env
        .eval("return C_TradeSkillUI.GetConcentrationCurrencyID(164)")
        .unwrap();

    assert_eq!(concentration_currency_id, 0);
}

#[cfg(trade_skill_ui_api)]
#[test]
fn trade_skill_set_recipe_tracked_accepts_missing_recrafting_flag() {
    let env = env();
    env.eval::<()>("C_TradeSkillUI.SetRecipeTracked(1001, true)")
        .unwrap();
}

#[test]
fn test_profession_info_mining() {
    let env = env();
    let (name, skill): (String, i32) = env
        .eval("local n, _, s = GetProfessionInfo(2); return n, s")
        .unwrap();
    assert_eq!(name, "Mining");
    assert_eq!(skill, 90);
}

/// The addon finds the line of the last value of `GetProfessionInfo`. On Forever a profession and its
/// expansion line have the same name, and the later record stays in the table of the addon.
#[cfg(trade_skill_ui_api)]
#[test]
fn get_profession_info_exposes_skill_line_name_for_addon_lookup() {
    let env = env();
    let expected = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        (2907, 2916)
    } else if cfg!(feature = "client-wowforever") {
        (2938, 2946)
    } else {
        (164, 186)
    };
    let actual: (i32, i32) = env
        .eval(
            r#"
            local skillLinesLUT = {}
            for _, skillLine in ipairs(C_TradeSkillUI.GetAllProfessionTradeSkillLines()) do
                skillLinesLUT[C_TradeSkillUI.GetTradeSkillDisplayName(skillLine)] = skillLine
            end

            local professions = { GetProfessions() }
            local function lineOf(profession)
                return skillLinesLUT[select(11, GetProfessionInfo(profession))]
            end
            return lineOf(professions[1]), lineOf(professions[2])
            "#,
        )
        .unwrap();

    assert_eq!(actual, expected);
}

/// Clean-room answer 165: all `SkillLine` records of category 11, learned or not. The base table of
/// Retail has 157 of them and no line 2938.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn all_trade_skill_lines_are_professions_and_their_expansion_lines() {
    let env = env();
    let is_forever = cfg!(feature = "client-wowforever");
    let expected_count = if is_forever { 20 } else { 157 };
    let (count, has_classic, has_midnight, has_forever): (i32, bool, bool, bool) = env
        .eval(
            r#"
            local trade, listed, last = C_TradeSkillUI, {}, 0
            local lines = trade.GetAllProfessionTradeSkillLines()
            for _, line in ipairs(lines) do
                assert(line > last and trade.GetTradeSkillDisplayName(line) ~= "", line)
                listed[line], last = true, line
            end
            assert(listed[164] and listed[186] and listed[165], "a profession")
            assert(not listed[185] and not listed[356], "Cooking and Fishing have another category")
            local first, second = GetProfessions()
            assert(first and second, "the learned professions")
            return #lines, listed[2477] == true, listed[2907] == true, listed[2938] == true
            "#,
        )
        .unwrap();
    assert_eq!(count, expected_count);
    assert_eq!((has_classic, has_midnight), (!is_forever, !is_forever));
    assert_eq!(has_forever, is_forever);
}

/// Clean-room answer 159, A.1: the rank and the last name are of one line, the seventh value is the
/// profession.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn get_profession_info_names_the_line_of_its_rank() {
    let env = env();
    let read = || -> (String, i32, i32, String) {
        env.eval(
            "local name, _, rank, _, _, _, line, _, _, _, lineName = GetProfessionInfo(1); \
             return name, rank, line, lineName",
        )
        .unwrap()
    };
    let expected = |rank: i32, line_name: &str| {
        let name = String::from("Blacksmithing");
        (name, rank, 164, line_name.to_string())
    };
    assert_eq!(read(), expected(80, "Midnight Blacksmithing"));
    let unlearned = LineRank {
        current: 0,
        maximum: 0,
    };
    {
        let mut sim = env.state().borrow_mut();
        sim.crafting.skill_ranks.insert(NEWEST_LINE, unlearned);
    }
    assert_eq!(read(), expected(60, "Khaz Algar Blacksmithing"));
}

#[cfg(trade_skill_ui_api)]
#[test]
fn test_get_profession_skill_line_id_maps_known_profession_enums() {
    let env = env();
    let (blacksmithing, mining): (i32, i32) = env
        .eval(
            r#"
            return C_TradeSkillUI.GetProfessionSkillLineID(Enum.Profession.Blacksmithing),
                C_TradeSkillUI.GetProfessionSkillLineID(Enum.Profession.Mining)
            "#,
        )
        .unwrap();
    assert_eq!(blacksmithing, 164);
    assert_eq!(mining, 186);
}

#[test]
fn test_trade_skill_display_name_maps_known_skill_lines() {
    let env = env();
    let (blacksmithing, mining, unknown): (String, String, String) = env
        .eval(
            r#"
            return C_TradeSkillUI.GetTradeSkillDisplayName(164),
                   C_TradeSkillUI.GetTradeSkillDisplayName(186),
                   C_TradeSkillUI.GetTradeSkillDisplayName(999999)
            "#,
        )
        .unwrap();
    assert_eq!(blacksmithing, "Blacksmithing");
    assert_eq!(mining, "Mining");
    assert_eq!(unknown, "");
}

#[test]
fn test_profession_info_exposes_spell_slots_for_professions_book_buttons() {
    let env = env();
    let (num_spells_1, num_spells_2, bs_spell_id, mining_spell_id): (i32, i32, i32, i32) = env
        .eval(
            r#"
            local _, _, _, _, numSpells1, spellOffset1 = GetProfessionInfo(1)
            local _, _, _, _, numSpells2, spellOffset2 = GetProfessionInfo(2)

            local bsInfo = C_SpellBook.GetSpellBookItemInfo(spellOffset1 + 1, Enum.SpellBookSpellBank.Player)
            local miningInfo = C_SpellBook.GetSpellBookItemInfo(spellOffset2 + 1, Enum.SpellBookSpellBank.Player)
            return numSpells1, numSpells2, bsInfo and bsInfo.spellID or 0, miningInfo and miningInfo.spellID or 0
            "#,
        )
        .unwrap();

    assert!(num_spells_1 > 0);
    assert!(num_spells_2 > 0);
    assert_eq!(bs_spell_id, 2018);
    // Forever and the Classic clients open the window with Smelting.
    let mining = if cfg!(feature = "retail-12-1-5") {
        2575
    } else {
        2656
    };
    assert_eq!(mining_spell_id, mining);
}

// ============================================================================
// C_TradeSkillUI
// ============================================================================

#[cfg(trade_skill_ui_api)]
#[test]
fn test_base_profession_info() {
    let env = env();
    env.exec(r#"
        assert(C_TradeSkillUI.GetBaseProfessionInfo().professionID == 0)
        for _, expected in ipairs({{164, 1, 'Blacksmithing'}, {186, 6, 'Mining'}}) do
            assert(C_TradeSkillUI.OpenTradeSkill(expected[1]))
            local i = C_TradeSkillUI.GetBaseProfessionInfo()
            assert(i.professionID == expected[1] and i.profession == expected[2] and i.professionName == expected[3])
            C_TradeSkillUI.CloseTradeSkill()
            assert(C_TradeSkillUI.GetBaseProfessionInfo().professionID == 0)
        end
    "#).unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn professions_game_env() -> wow_ui_sim::lua_api::WowLuaEnv {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env
}

#[cfg(feature = "client-retail")]
#[test]
fn stock_profession_window_has_an_orders_tab_for_blacksmithing_but_not_for_mining() {
    professions_game_env()
        .exec(
            r#"
        local function tabShown(skill)
            OpenProfessionUIToSkillLine(skill)
            assert(ProfessionsFrame:IsVisible())
            local shown = ProfessionsFrame:GetTabButton(ProfessionsFrame.craftingOrdersTabID):IsShown()
            C_TradeSkillUI.CloseTradeSkill()
            return shown
        end
        assert(C_CraftingOrders.ShouldShowCraftingOrderTab() == false)
        assert(tabShown(164) and not tabShown(186))
        local has = C_CraftingOrders.SkillLineHasOrders
        assert(has(2907) and not has(164) and not has(2916) and not has(0))
        assert(not pcall(has))
        "#,
        )
        .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn stock_source_filter_lists_and_hides_the_recipes_of_a_source() {
    professions_game_env()
        .exec(
            r#"
        OpenProfessionUIToSkillLine(164)
        local trade = C_TradeSkillUI
        local sources = {}
        for index = 1, C_PetJournal.GetNumPetSources() do
            if trade.IsAnyRecipeFromSource(index) then table.insert(sources, index) end
        end
        -- Quest, Vendor and Profession.
        assert(table.concat(sources, ",") == "2,3,4", table.concat(sources, ","))
        assert(trade.GetRecipeSourceText(438914):find("Hotharn", 1, true))
        local function listed(recipe)
            return tContains(trade.GetFilteredRecipeIDs(), recipe)
        end
        assert(listed(438914) and listed(450216))
        trade.SetRecipeSourceTypeFilter(3, true)
        assert(not listed(438914) and listed(450216))
        assert(not Professions.AreAllSourcesUnfiltered())
        Professions.SetAllSourcesFiltered(false)
        assert(listed(438914) and Professions.AreAllSourcesUnfiltered())
        assert(not pcall(trade.IsAnyRecipeFromSource))
        "#,
        )
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_crafting_selection_displays_two_recipe_outputs() {
    let env = crate::common::forever_game_env();
    env.exec(r#"
        OpenProfessionUIToSkillLine(164)
        local page = ProfessionsFrame.CraftingPage
        assert(page:IsVisible())
        for _, recipe in ipairs({{2660,2862,'Rough Sharpening Stone',135248}, {2662,2852,'Copper Chain Pants',134583}}) do
            page:SelectRecipe(C_TradeSkillUI.GetRecipeInfo(recipe[1]))
            local form = page.SchematicForm
            local schematic = C_TradeSkillUI.GetRecipeSchematic(recipe[1], false)
            local output = C_TradeSkillUI.GetRecipeOutputItemData(recipe[1], {})
            assert(schematic.outputItemID == recipe[2] and output.itemID == recipe[2])
            assert(output.icon == recipe[4] and output.hyperlink:find(recipe[3],1,true))
            assert(form.OutputText:GetText() and form.OutputText:GetText():find(recipe[3],1,true))
            assert(form.OutputIcon.Icon:GetTexture() == recipe[4])
            assert(form.FavoriteButton:IsVisible())
            assert(form.FavoriteButton:GetLeft() >= page:GetLeft())
            assert(form.FavoriteButton:GetRight() <= page:GetRight())
        end
    "#).unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const CRAFTING_SESSION_ROWS: &str = r#"
        -- Retail opens the newest expansion line that the character knows.
        local smithing, mining, listed = 164, 186, 2660
        -- Forever lists Smelt Copper. The character of Retail knows no recipe of Mining.
        local mined, minesRecipes = 2657, true
        if WOW_PROJECT_ID == WOW_PROJECT_MAINLINE then
            smithing, mining, listed = 2907, 2916, 1229598
            mined, minesRecipes = listed, false
        end
        local function open(skill, line, expected, hasRecipes)
            OpenProfessionUIToSkillLine(skill)
            local p = ProfessionsFrame.CraftingPage
            assert(p:IsVisible() and p.professionInfo.professionID == line)
            local provider = p.RecipeList.ScrollBox:GetDataProvider()
            local found = false
            for _, node in provider:EnumerateEntireRange() do
                local recipe = node:GetData().recipeInfo
                if recipe and recipe.recipeID == expected then found = true end
            end
            assert(found == hasRecipes)
            assert((provider:GetSize(true) > 0) == hasRecipes)
            local visibleRecipe = false
            for _, row in ipairs(p.RecipeList.ScrollBox:GetFrames()) do
                local node = row:GetElementData()
                local recipe = node and node:GetData().recipeInfo
                if recipe and row:IsVisible() and row.Label:GetText() == C_TradeSkillUI.GetRecipeInfo(expected).name then
                    visibleRecipe = true
                end
            end
            assert(visibleRecipe == hasRecipes, 'visible recipe row for '..skill)
            if hasRecipes then assert(p.SchematicForm:GetRecipeInfo() ~= nil) end
        end
        open(164, smithing, listed, true)
        open(186, mining, mined, minesRecipes)
        C_TradeSkillUI.CloseTradeSkill()
        assert(C_TradeSkillUI.GetBaseProfessionInfo().professionID == 0)
        assert(not ProfessionsFrame:IsShown())
    "#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_crafting_page_populates_new_profession_session() {
    // Retail's existing same-dispatch event removal gap leaves the crafting child hidden
    // on reopen. Forever must still demonstrate the complete visible lifecycle.
    let script = if cfg!(feature = "client-wowforever") {
        format!("{CRAFTING_SESSION_ROWS}\nopen(164, smithing, listed, true)")
    } else {
        CRAFTING_SESSION_ROWS.to_owned()
    };
    professions_game_env().exec(&script).unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_professions_close_notifies_only_open_npc_session() {
    let env = professions_game_env();
    env.exec(
        r#"
        NpcClosedCount = 0
        local observer = CreateFrame('Frame')
        observer:RegisterEvent('GARRISON_TRADESKILL_NPC_CLOSED')
        observer:SetScript('OnEvent', function() NpcClosedCount = NpcClosedCount + 1 end)
        OpenProfessionUIToSkillLine(164)
        assert(not C_TradeSkillUI.IsNPCCrafting())
        HideUIPanel(ProfessionsFrame)
        assert(NpcClosedCount == 0)
        OpenProfessionUIToSkillLine(164)
    "#,
    )
    .unwrap();
    env.state()
        .borrow_mut()
        .crafting
        .garrison_trade_skill_npc_open = true;
    env.exec(
        r#"
        assert(C_TradeSkillUI.IsNPCCrafting())
        HideUIPanel(ProfessionsFrame)
        assert(not C_TradeSkillUI.IsNPCCrafting() and NpcClosedCount == 1)
        assert(not ProfessionsFrame:IsShown())
        C_Garrison.CloseGarrisonTradeskillNPC()
        assert(NpcClosedCount == 1)
    "#,
    )
    .unwrap();
}

#[cfg(trade_skill_ui_api)]
#[test]
fn test_child_profession_info() {
    let env = env();
    let id: i32 = env
        .eval("return C_TradeSkillUI.GetChildProfessionInfo().professionID")
        .unwrap();
    assert_eq!(id, 164);
}

#[cfg(trade_skill_ui_api)]
#[test]
fn test_is_trade_skill_ready() {
    let env = env();
    let ready: bool = env
        .eval("return C_TradeSkillUI.IsTradeSkillReady()")
        .unwrap();
    assert!(ready);
}

/// The number of recipes that the character knows, Blacksmithing and Mining. Retail and PTR have
/// none of Mining.
const RECIPE_COUNT: i32 = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
    34
} else if cfg!(feature = "client-wowforever") {
    29 + 4
} else if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
    22 + 4
} else if cfg!(feature = "client-wrath") {
    20 + 3
} else {
    20 + 5
};

/// The open profession lists its own recipes only.
#[cfg(all(
    trade_skill_ui_api,
    not(any(feature = "client-retail", feature = "client-ptr"))
))]
#[test]
fn mining_lists_the_smelting_recipes_only() {
    let env = env();
    env.exec(
        r#"
        local trade = C_TradeSkillUI
        local function listed(ids)
            local set = {}
            for _, id in ipairs(ids) do set[id] = true end
            return set
        end
        assert(trade.OpenTradeSkill(186))
        for _, ids in ipairs({ trade.GetAllRecipeIDs(), trade.GetFilteredRecipeIDs() }) do
            local set = listed(ids)
            assert(set[2657] and set[2659] and not set[2660], "Smelt Copper and Bronze, no stone")
        end
        assert(trade.OpenTradeSkill(164))
        local set = listed(trade.GetFilteredRecipeIDs())
        assert(set[2660] and not set[2657], "Blacksmithing")
        "#,
    )
    .unwrap();
}

/// The category name of Rough Sharpening Stone, as a Lua value.
const STONE_CATEGORY: &str = if cfg!(feature = "client-wowforever") {
    "'Weapon Stones'"
} else if cfg!(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists"
)) {
    "'Weapon Mods'"
} else {
    "nil"
};

/// A recipe with more than one reagent: its ID, the reagent items and the second quantity.
const MULTI_REAGENT_RECIPE: (i32, &[i32], i32) =
    if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        (1229598, &[238528, 237366, 238204], 2)
    } else {
        (3323, &[2840, 3470], 2)
    };

#[cfg(trade_skill_ui_api)]
#[test]
fn test_all_recipe_ids_count() {
    let env = env();
    let count: i32 = env
        .eval("return #C_TradeSkillUI.GetAllRecipeIDs()")
        .unwrap();
    assert_eq!(count, RECIPE_COUNT);
}

#[cfg(trade_skill_ui_api)]
#[test]
fn blacksmithing_recipes_include_wago_db2_examples_for_each_expansion() {
    let env = env();
    // The other clients have only the first row.
    let known_rows = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        12
    } else {
        1
    };
    env.exec(&format!(
        "KNOWN_ROWS = {known_rows}; STONE_CATEGORY = {STONE_CATEGORY}"
    ))
    .unwrap();
    let result: String = env
        .eval(
            r#"
            local expected = {
                {2660, "Rough Sharpening Stone", "Weapon Mods"},
                {29545, "Fel Iron Plate Gloves", "Armor"},
                {52567, "Cobalt Legplates", "Armor"},
                {76178, "Folded Obsidium", "Materials"},
                {122568, "Spiritguard Helm", "Helms"},
                {171690, "Truesteel Ingot", "Reagents and Research"},
                {182928, "Leystone Armguards", "Armor"},
                {253110, "Monel-Hardened Hoofplates", "Other"},
                {307611, "Shadowghast Ingot", "Reagents"},
                {365729, "Primal Molten Warglaive", "Weapons"},
                {438914, "Algari Competitor's Plate Breastplate", "Competitor's Plate (PvP)"},
                {1229598, "Sun-Blessed Blacksmith's Hammer", "Profession Equipment"},
            }

            for row = #expected, KNOWN_ROWS + 1, -1 do
                local recipeID = table.remove(expected, row)[1]
                if C_TradeSkillUI.GetRecipeSchematic(recipeID) ~= nil then
                    return "recipe of another client:" .. recipeID
                end
            end

            for _, item in ipairs(expected) do
                local recipe = C_TradeSkillUI.GetRecipeInfo(item[1])
                if not recipe then
                    return "missing_recipe=" .. item[1]
                end
                if recipe.name ~= item[2] then
                    return "name=" .. item[1] .. ":" .. tostring(recipe.name)
                end

                local category = C_TradeSkillUI.GetCategoryInfo(recipe.categoryID)
                local name = item[3]
                if item[1] == 2660 then name = STONE_CATEGORY end
                if (category and category.name) ~= name then
                    return "category=" .. item[1] .. ":" .. tostring(category and category.name)
                end
            end

            return "ok"
            "#,
        )
        .unwrap();

    assert_eq!(result, "ok");
}

#[cfg(trade_skill_ui_api)]
#[test]
fn trade_skill_recipes_are_visible_in_blacksmithing_skill_line() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            if not C_TradeSkillUI.IsRecipeInSkillLine(2660, 164) then
                return "classic_recipe_hidden"
            end
            if C_TradeSkillUI.IsRecipeInSkillLine(2660, 186) then
                return "classic_recipe_in_mining"
            end
            if C_TradeSkillUI.GetRecipeInfo(2660).maxTrivialLevel == nil then
                return "missing_max_trivial"
            end
            if #C_TradeSkillUI.GetRecipeRequirements(2660) ~= 0 then
                return "requirements"
            end
            if C_TradeSkillUI.GetCraftableCount(2660) ~= 0 then
                return "craftable_count"
            end
            if C_TradeSkillUI.GetRecipeSchematic(2660).outputItemID ~= 2862 then
                return "output_item"
            end
            local outputItemData = C_TradeSkillUI.GetRecipeOutputItemData(2660)
            if type(outputItemData) ~= "table" then
                return "missing_output_data"
            end
            if outputItemData.itemID ~= 2862 then
                return "output_item_data"
            end
            if type(C_TradeSkillUI.GetRecipeDescription(2660)) ~= "string" then
                return "missing_description"
            end

            return "ok"
            "#,
        )
        .unwrap();

    assert_eq!(result, "ok");
}

#[cfg(trade_skill_ui_api)]
#[test]
fn wago_blacksmithing_recipes_have_output_icons_and_reagents() {
    let env = env();
    // The other clients have only the first row.
    let known_rows = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        6
    } else {
        1
    };
    env.exec(&format!("KNOWN_ROWS = {known_rows}")).unwrap();
    let result: String = env
        .eval(
            r#"
            local expected = {
                {2660, 2862, 2835, 1},
                {29545, 23482, 23445, 4},
                {52567, 39086, 36916, 5},
                {365729, 190508, 189541, 17},
                {438914, 217143, 222426, 6},
                {1229598, 238018, 238528, 1},
            }
            for row = #expected, KNOWN_ROWS + 1, -1 do
                local recipeID = table.remove(expected, row)[1]
                if C_TradeSkillUI.GetRecipeSchematic(recipeID) ~= nil then
                    return "recipe of another client:" .. recipeID
                end
            end

            for _, row in ipairs(expected) do
                local recipeID, outputItemID, reagentItemID, reagentCount = unpack(row)
                local output = C_TradeSkillUI.GetRecipeOutputItemData(recipeID)
                if output.itemID ~= outputItemID then
                    return "output=" .. recipeID .. ":" .. tostring(output.itemID)
                end
                if type(output.icon) ~= "number" or output.icon <= 0 then
                    return "icon=" .. recipeID .. ":" .. tostring(output.icon)
                end
                if C_TradeSkillUI.GetRecipeSchematic(recipeID).outputItemID ~= outputItemID then
                    return "schematic_output=" .. recipeID
                end
                local slot = C_TradeSkillUI.GetRecipeSchematic(recipeID, false).reagentSlotSchematics[1]
                if slot == nil then return "reagents=0:" .. recipeID end
                local reagent = slot.reagents[1]
                if reagent.itemID ~= reagentItemID then
                    return "reagent=" .. recipeID .. ":" .. tostring(reagent.itemID)
                end
                if slot.quantityRequired ~= reagentCount then
                    return "reagent_count=" .. recipeID .. ":" .. tostring(slot.quantityRequired)
                end
                if C_Item.GetItemNameByID(reagent.itemID) == nil then
                    return "reagent_name=" .. recipeID
                end
            end

            return "ok"
            "#,
        )
        .unwrap();

    assert_eq!(result, "ok");
}

#[cfg(trade_skill_ui_api)]
#[test]
fn test_filtered_recipe_ids_nonempty() {
    let env = env();
    let count: i32 = env
        .eval("return #C_TradeSkillUI.GetFilteredRecipeIDs()")
        .unwrap();
    assert!(count > 0);
}

#[cfg(trade_skill_ui_api)]
#[test]
#[cfg(not(modern_retail_api))]
fn test_trade_skill_lists_and_counts_are_seeded() {
    let env = env();
    env.exec(&format!("RECIPE_COUNT = {RECIPE_COUNT}")).unwrap();
    let result: String = env
        .eval(
            r#"
            local professions = C_TradeSkillUI.GetProfessions()
            if professions[1] ~= 164 or professions[2] ~= 186 then
                return "professionIDs=" .. tostring(professions[1]) .. "," .. tostring(professions[2])
            end
            if #professions ~= 2 then return "professions=" .. #professions end
            if C_TradeSkillUI.GetCraftingOrderCount() ~= 0 then
                return "orderCount=" .. tostring(C_TradeSkillUI.GetCraftingOrderCount())
            end
            if C_TradeSkillUI.GetNumRecipes() ~= RECIPE_COUNT then
                return "numRecipes=" .. tostring(C_TradeSkillUI.GetNumRecipes())
            end
            if C_TradeSkillUI.GetNumTradeSkills() ~= RECIPE_COUNT then
                return "numTradeSkills=" .. tostring(C_TradeSkillUI.GetNumTradeSkills())
            end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[cfg(trade_skill_ui_api)]
#[test]
fn test_recipe_info_valid() {
    let env = env();
    let (id, name, learned, craftable): (i32, String, bool, bool) = env
        .eval(
            "local r = C_TradeSkillUI.GetRecipeInfo(2660); \
             return r.recipeID, r.name, r.learned, r.craftable",
        )
        .unwrap();
    assert_eq!(id, 2660);
    assert_eq!(name, "Rough Sharpening Stone");
    assert!(learned);
    assert!(craftable);
}

#[cfg(trade_skill_ui_api)]
#[test]
fn test_recipe_info_unknown() {
    let env = env();
    let id: i32 = env
        .eval("return C_TradeSkillUI.GetRecipeInfo(999999).recipeID")
        .unwrap();
    assert_eq!(id, 0);
}

#[cfg(trade_skill_ui_api)]
#[test]
fn test_recipe_schematic_has_reagents() {
    let env = env();
    let (id, name, output, min, max, count, slot_index, item, quantity): (
        i32,
        String,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
    ) = env
        .eval(
            r#"
            local s = C_TradeSkillUI.GetRecipeSchematic(2662)
            local slot = s.reagentSlotSchematics[1]
            return s.recipeID, s.name, s.outputItemID, s.quantityMin, s.quantityMax,
                #s.reagentSlotSchematics, slot.slotIndex, slot.reagents[1].itemID,
                slot.quantityRequired
            "#,
        )
        .unwrap();
    assert_eq!(id, 2662);
    assert_eq!(name, "Copper Chain Pants");
    assert_eq!(output, 2852);
    assert_eq!((min, max), (1, 1));
    assert_eq!(count, 1);
    assert_eq!(slot_index, 1);
    assert_eq!(item, 2840);
    assert_eq!(quantity, 4);
}

#[cfg(trade_skill_ui_api)]
#[test]
fn test_recipe_profession_and_item_links_exist() {
    let env = env();
    let (line, name) = PANTS_LINE;
    let maximum = if MODERN { 100 } else { 150 };
    env.exec(&format!(
        "LINE, LINE_NAME, MAXIMUM = {line}, '{name}', {maximum}"
    ))
    .unwrap();
    let result: String = env
        .eval(
            r#"
            local info = C_TradeSkillUI.GetProfessionInfoByRecipeID(2662)
            if info.professionID ~= LINE then return "professionID=" .. tostring(info.professionID) end
            if info.professionName ~= LINE_NAME then return "professionName=" .. tostring(info.professionName) end

            local recipeLink = C_TradeSkillUI.GetRecipeItemLink(2662)
            if not recipeLink or not recipeLink:find("Hitem:2852") then return "recipeLink=" .. tostring(recipeLink) end

            local tradeLink = C_TradeSkillUI.GetTradeSkillListLink()
            if not tradeLink or not tradeLink:find("Htrade:164:80:" .. MAXIMUM) then return "tradeLink=" .. tostring(tradeLink) end
            if not tradeLink:find("%[Blacksmithing%]") then return "tradeLinkName=" .. tostring(tradeLink) end

            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[cfg(trade_skill_ui_api)]
#[test]
fn test_recipe_schematic_unknown_short_circuits_before_reagent_construction() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local function restore(recipeID)
                local schematicInfo = C_TradeSkillUI.GetRecipeSchematic(recipeID, false)
                if not schematicInfo then
                    return "skipped"
                end
                for _ in pairs(schematicInfo.reagentSlotSchematics) do end
                return "constructed"
            end
            return restore(1228977)
            "#,
        )
        .unwrap();
    assert_eq!(result, "skipped");
}

#[cfg(trade_skill_ui_api)]
#[test]
#[cfg(not(modern_retail_api))]
fn test_recipe_reagent_info_and_links_are_seeded() {
    let env = env();
    let (recipe, reagents, quantity) = MULTI_REAGENT_RECIPE;
    env.exec(&format!(
        "RECIPE, COUNT, SECOND, QUANTITY = {recipe}, {}, {}, {quantity}",
        reagents.len(),
        reagents[1]
    ))
    .unwrap();
    let result: String = env
        .eval(
            r#"
            if C_TradeSkillUI.GetRecipeNumReagents(RECIPE) ~= COUNT then
                return "count=" .. tostring(C_TradeSkillUI.GetRecipeNumReagents(RECIPE))
            end

            local reagent = C_TradeSkillUI.GetRecipeReagentInfo(RECIPE, 2)
            if reagent.itemID ~= SECOND then return "itemID=" .. tostring(reagent.itemID) end
            if reagent.numRequired ~= QUANTITY then return "numRequired=" .. tostring(reagent.numRequired) end

            reagent = C_TradeSkillUI.GetRecipeReagentInfo(2662, 1)
            if reagent.name ~= "Copper Bar" then return "name=" .. tostring(reagent.name) end
            local link = C_TradeSkillUI.GetRecipeReagentItemLink(2662, 1)
            if not link or not link:find("Hitem:2840") then return "link=" .. tostring(link) end

            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[cfg(trade_skill_ui_api)]
#[test]
fn recipe_categories_come_from_the_client_table() {
    let env = env();
    // `TradeSkillCategory` of the client: number of primary categories, then the parent of the
    // stone's row. Retail and PTR: 12 roots and the flagged category of 12 learned lines.
    let expected = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        (24, 590)
    } else if cfg!(feature = "client-wowforever") {
        (1, 2425)
    } else if cfg!(feature = "client-mists") {
        (10, -1)
    } else {
        (0, -1)
    };
    let actual: (i32, i32) = env
        .eval(
            "local recipe = C_TradeSkillUI.GetRecipeInfo(2660); \
             local category = C_TradeSkillUI.GetCategoryInfo(recipe.categoryID); \
             local count = select('#', C_TradeSkillUI.GetCategories()); \
             return count, category and category.parentCategoryID or -1",
        )
        .unwrap();
    assert_eq!(actual, expected);
}

#[cfg(trade_skill_ui_api)]
#[test]
fn categories_are_in_order_and_only_a_flagged_one_has_a_parent() {
    let env = env();
    env.exec(
        r#"
        local lastOrder, lastName = -1, ""
        for _, id in ipairs({C_TradeSkillUI.GetCategories()}) do
            local info = C_TradeSkillUI.GetCategoryInfo(id)
            assert(info.parentCategoryID == nil or info.hasProgressBar, info.name)
            assert(info.uiOrder > lastOrder or info.uiOrder == lastOrder and info.name > lastName, info.name)
            lastOrder, lastName = info.uiOrder, info.name
            local supplied = {parentCategoryID = 7}
            assert(C_TradeSkillUI.GetCategoryInfo(id, supplied) == supplied)
            -- Only a positive parent ID is written (clean room 150, section 6).
            local parent = info.parentCategoryID or 7
            assert(supplied.categoryID == id and supplied.parentCategoryID == parent, "an old parent stays")
        end
        "#,
    )
    .unwrap();
}

/// Retail and PTR read the rank of the recipe's line: Classic 300 of 300, Shadowlands 50 of 100,
/// Kul Tiran 100 of 175, Khaz Algar 60 of 100. The other clients have rank 80 of one line.
#[cfg(trade_skill_ui_api)]
#[test]
fn recipe_difficulty_follows_the_skill_line_ranks() {
    let env = env();
    let read = |recipe: i32| -> (i32, i32, i32, bool) {
        env.eval(&format!(
            "local r = C_TradeSkillUI.GetRecipeInfo({recipe}); \
             return r.relativeDifficulty, r.maxTrivialLevel, r.numSkillUps, r.canSkillUp"
        ))
        .unwrap()
    };
    if !HAS_EXPANSION_WINDOW {
        assert_eq!(read(2660), (3, 55, 1, true));
        assert_eq!(read(2662), (2, 90, 1, true));
        return;
    }
    assert_eq!(read(2660), (3, 55, 1, false));
    assert_eq!(read(2662), (3, 90, 1, false));
    assert_eq!(read(307663), (3, 35, 1, true));
    assert_eq!(read(253110), (3, 100, 1, true));
    // Three skill points in the table.
    assert_eq!(read(450224), (0, 100, 3, true));
}

/// Every reader takes the rank from the same state.
#[cfg(trade_skill_ui_api)]
#[test]
fn a_changed_rank_is_the_same_for_every_reader() {
    let env = env();
    let rank = LineRank {
        current: 60,
        maximum: 125,
    };
    for line in [NEWEST_LINE, PANTS_LINE.0] {
        let mut sim = env.state().borrow_mut();
        sim.crafting.skill_ranks.insert(line, rank);
    }
    env.exec(
        r#"
        local _, _, rank, maximum = GetProfessionInfo(1)
        assert(rank == 60 and maximum == 125, "GetProfessionInfo")
        local child = C_TradeSkillUI.GetChildProfessionInfo()
        assert(child.skillLevel == 60 and child.maxSkillLevel == 125, "GetChildProfessionInfo")
        local line = C_TradeSkillUI.GetProfessionInfoByRecipeID(2662)
        assert(line.skillLevel == 60 and line.maxSkillLevel == 125, "GetProfessionInfoByRecipeID")
        assert(C_TradeSkillUI.GetTradeSkillListLink():find("Htrade:164:60:125", 1, true), "link")
        assert(C_TradeSkillUI.GetRecipeInfo(2662).relativeDifficulty == 1, "yellow at rank 60")
        "#,
    )
    .unwrap();
    if MODERN {
        env.exec(
            r#"
            assert(C_TradeSkillUI.OpenTradeSkill(164))
            local base = C_TradeSkillUI.GetBaseProfessionInfo()
            assert(base.skillLevel == 60 and base.maxSkillLevel == 125, "GetBaseProfessionInfo")
            "#,
        )
        .unwrap();
    } else {
        env.exec(
            r#"
            assert(C_TradeSkillUI.OpenTradeSkill(164))
            local _, rank, maximum = GetTradeSkillLine()
            assert(rank == 60 and maximum == 125, "the Classic window")
            "#,
        )
        .unwrap();
    }
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_profession_opens_with_its_newest_line_and_keeps_a_selected_one() {
    let env = env();
    env.exec(
        r#"
        local trade = C_TradeSkillUI
        assert(trade.OpenTradeSkill(164))
        assert(trade.GetBaseProfessionInfo().professionID == 164)
        local newest = trade.GetChildProfessionInfo()
        assert(newest.professionID == 2907 and newest.professionName == "Midnight Blacksmithing")
        assert(newest.expansionName == "Midnight" and newest.parentProfessionID == 164)
        assert(newest.parentProfessionName == "Blacksmithing")
        assert(newest.skillLevel == 80 and newest.maxSkillLevel == 100)
        local lines = trade.GetChildProfessionInfos()
        assert(#lines == 12 and lines[1].professionID == 2907 and lines[12].professionID == 2477)
        assert(lines[12].skillLevel == 300 and lines[12].maxSkillLevel == 300)
        local listed = {}
        for _, id in ipairs({trade.GetCategories()}) do listed[id] = true end
        assert(listed[2142] and listed[589], "the categories of all lines")

        trade.SetProfessionChildSkillLineID(2477)
        assert(trade.GetChildProfessionInfo().professionID == 2477)
        assert(trade.OpenTradeSkill(164))
        assert(trade.GetChildProfessionInfo().professionID == 2477, "the selected line stays")
        assert(trade.OpenTradeSkill(186))
        assert(trade.GetChildProfessionInfo().professionID == 2916, "another profession")
        assert(trade.OpenTradeSkill(164))
        assert(trade.GetChildProfessionInfo().professionID == 2477, "the saved line")
        trade.CloseTradeSkill()
        assert(trade.OpenTradeSkill(164))
        assert(trade.GetChildProfessionInfo().professionID == 2477, "the saved line after a close")
        "#,
    )
    .unwrap();
}

/// VERIFIED on Forever (clean-room answers 232 and 233, d): the parent category of the recipes is on
/// the line of the profession and no first category has the progress bar flag, so no line is a
/// candidate and the child is 0. Answer 159, A.2: a reopen keeps the line.
#[cfg(feature = "client-wowforever")]
#[test]
fn a_profession_without_a_candidate_has_no_child_line() {
    let env = env();
    env.exec(
        r#"
        local trade = C_TradeSkillUI
        local function opened(profession)
            assert(trade.OpenTradeSkill(profession))
            return trade.GetChildProfessionInfo().professionID
        end
        assert(opened(164) == 0)
        local child = trade.GetChildProfessionInfo()
        assert(child.sourceCounter == 0 and child.professionName == "")
        assert(trade.GetBaseProfessionInfo().professionID == 164)
        assert(select('#', trade.GetCategories()) == 1)
        trade.SetRecipeFavorite(2662, true)
        assert(trade.IsRecipeFavorite(2662), "the open profession")
        assert(opened(164) == 0 and trade.GetBaseProfessionInfo().sourceCounter == 1, "a reopen")
        trade.SetProfessionChildSkillLineID(2938)
        assert(opened(164) == 2938, "the active profession keeps its line")
        assert(opened(186) == 0)
        assert(opened(164) == 0, "the saved line is no candidate")
        "#,
    )
    .unwrap();
}

/// VERIFIED on Retail (clean-room answers 232 and 233, d): a line with a learned recipe is a
/// candidate without a rank; a line without one needs a rank. Without a candidate the child is 0,
/// not the profession. INFERRED: the same for `OpenTradeSkill`.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_profession_without_a_candidate_has_no_child_line() {
    let env = env();
    forget_child_lines(&env, 164);
    forget_child_lines(&env, 186);
    env.exec(
        r#"
        local trade = C_TradeSkillUI
        assert(trade.OpenTradeSkill(164))
        assert(trade.GetChildProfessionInfo().professionID == 2907, "a learned recipe")

        assert(trade.OpenTradeSkill(186))
        local child, base = trade.GetChildProfessionInfo(), trade.GetBaseProfessionInfo()
        assert(child.professionID == 0 and child.sourceCounter == 0, child.professionID)
        assert(child.professionName == "" and child.expansionName == "")
        assert(base.professionID == 186)
        assert(#trade.GetChildProfessionInfos() == 12)
        assert(trade.OpenTradeSkill(186))
        assert(trade.GetBaseProfessionInfo().sourceCounter == base.sourceCounter, "a reopen")
        "#,
    )
    .unwrap();
}

/// VERIFIED on Forever (clean-room answer 233, b): the own profession view lists no line with rank 0.
#[cfg(feature = "client-wowforever")]
#[test]
fn a_line_without_a_rank_is_not_listed() {
    let env = env();
    env.exec(
        r#"
        assert(C_TradeSkillUI.OpenTradeSkill(164))
        local lines = C_TradeSkillUI.GetChildProfessionInfos()
        assert(#lines == 1 and lines[1].professionID == 2938, #lines)
        "#,
    )
    .unwrap();
    let unlearned = LineRank {
        current: 0,
        maximum: 0,
    };
    env.state()
        .borrow_mut()
        .crafting
        .skill_ranks
        .insert(2938, unlearned);
    env.exec("assert(#C_TradeSkillUI.GetChildProfessionInfos() == 0)")
        .unwrap();
}

/// Clean-room answer 233, c: the client sends `OPEN_RECIPE_RESPONSE` only for a recipe with two
/// nonzero skill lines. Each modeled recipe has both.
#[cfg(modern_retail_api)]
#[test]
fn each_recipe_sends_a_response_with_two_skill_lines() {
    let env = env();
    env.exec(
        r#"
        assert(C_TradeSkillUI.OpenTradeSkill(164))
        local responses, frame = 0, CreateFrame("Frame")
        frame:RegisterEvent("OPEN_RECIPE_RESPONSE")
        frame:SetScript("OnEvent", function(_, _, _, profession, expansion)
            if profession ~= 0 and expansion ~= 0 then responses = responses + 1 end
        end)
        local recipes = C_TradeSkillUI.GetAllRecipeIDs()
        for _, id in ipairs(recipes) do C_TradeSkillUI.OpenRecipe(id) end
        assert(#recipes > 0 and responses == #recipes, responses .. " of " .. #recipes)
        "#,
    )
    .unwrap();
}

/// VERIFIED on Retail and Forever (clean-room answer 233, a): no native `GetTradeSkillLine` in
/// `C_TradeSkillUI`. INFERRED on the other clients: no stock source and no wowless list has it.
#[test]
fn the_trade_skill_namespace_has_no_trade_skill_line() {
    let env = env();
    env.exec(
        r#"
        assert(rawget(C_TradeSkillUI, "GetTradeSkillLine") == nil)
        assert(C_TradeSkillUI.GetTradeSkillLine == nil)
        assert(C_TradeSkillUI.GetTradeSkillLine == nil, "a second lookup")
        "#,
    )
    .unwrap();
}

/// Take the rank of each line for an expansion of a profession.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
fn forget_child_lines(env: &wow_ui_sim::lua_api::WowLuaEnv, profession: i32) {
    let lines: String = env
        .eval(&format!(
            "assert(C_TradeSkillUI.OpenTradeSkill({profession})); \
             local ids = {{}} \
             for _, line in ipairs(C_TradeSkillUI.GetChildProfessionInfos()) do \
                 ids[#ids + 1] = line.professionID \
             end \
             C_TradeSkillUI.CloseTradeSkill() \
             return table.concat(ids, ' ')"
        ))
        .unwrap();
    let unlearned = LineRank {
        current: 0,
        maximum: 0,
    };
    let mut sim = env.state().borrow_mut();
    for line in lines.split(' ') {
        let line = line.parse().expect("line ID");
        sim.crafting.skill_ranks.insert(line, unlearned);
    }
}

/// Clean-room answer 159, A.3: recipe, line of the root category, line of the expansion.
#[cfg(modern_retail_api)]
#[test]
fn the_recipe_response_has_the_lines_of_the_category_tree() {
    let env = env();
    common::event_log::install(&env);
    env.exec("C_TradeSkillUI.OpenRecipe(2660)").unwrap();
    let events = common::event_log::take(&env);
    let response = format!("OPEN_RECIPE_RESPONSE|2660|164|{}", PANTS_LINE.0);
    assert!(events.ends_with(&[response]), "{events:?}");
    // Clean-room answer 230, Q1: the list update comes with the new data source, on a later tick.
    env.fire_on_update(0.016).unwrap();
    env.fire_on_update(0.016).unwrap();
    let later = common::event_log::take(&env);
    let updated = later.iter().any(|event| event == "TRADE_SKILL_LIST_UPDATE");
    assert!(updated, "{later:?}");
}

/// Record the trade skill events with the data source that each handler sees.
#[cfg(modern_retail_api)]
fn record_data_source(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    env.exec(
        r#"
        TradeLog = {}
        local frame = CreateFrame("Frame")
        for _, event in ipairs({
            "TRADE_SKILL_SHOW", "TRADE_SKILL_NAME_UPDATE", "TRADE_SKILL_LIST_UPDATE",
            "TRADE_SKILL_DATA_SOURCE_CHANGING", "TRADE_SKILL_DATA_SOURCE_CHANGED",
            "OPEN_RECIPE_RESPONSE", "TRADE_SKILL_CLOSE",
        }) do
            frame:RegisterEvent(event)
        end
        frame:SetScript("OnEvent", function(_, event)
            local trade = C_TradeSkillUI
            TradeLog[#TradeLog + 1] = table.concat({
                event, tostring(trade.IsDataSourceChanging()),
                trade.GetBaseProfessionInfo().professionID,
                trade.GetChildProfessionInfo().professionID,
            }, " ")
        end)
        "#,
    )
    .unwrap();
}

#[cfg(modern_retail_api)]
fn take_data_source_log(env: &wow_ui_sim::lua_api::WowLuaEnv) -> String {
    env.eval("local log = table.concat(TradeLog, ';'); TradeLog = {}; return log")
        .unwrap()
}

/// Open Mining, then ask for a Blacksmithing recipe. Returns the Mining child line.
#[cfg(modern_retail_api)]
fn switch_from_mining(env: &wow_ui_sim::lua_api::WowLuaEnv) -> i32 {
    record_data_source(env);
    env.exec(
        r#"
        assert(C_TradeSkillUI.OpenTradeSkill(186))
        MiningCategories = table.concat({C_TradeSkillUI.GetCategories()}, " ")
        TradeLog = {}
        "#,
    )
    .unwrap();
    let mining = env
        .eval("return C_TradeSkillUI.GetChildProfessionInfo().professionID")
        .unwrap();
    env.exec("C_TradeSkillUI.OpenRecipe(2660)").unwrap();
    mining
}

/// Clean-room answer 230, Q1: the order of the events and the data source in each handler.
#[cfg(modern_retail_api)]
#[test]
fn a_recipe_of_another_profession_changes_the_data_source_over_ticks() {
    let env = env();
    let mining = switch_from_mining(&env);
    let in_call =
        format!("TRADE_SKILL_SHOW true 164 {mining};OPEN_RECIPE_RESPONSE true 164 {mining}");
    assert_eq!(take_data_source_log(&env), in_call);
    env.fire_on_update(0.016).unwrap();
    let changing = format!("TRADE_SKILL_DATA_SOURCE_CHANGING true 164 {mining}");
    assert_eq!(take_data_source_log(&env), changing);
    // Clean-room answer 236, d: the categories are those of the old profession until the tick.
    env.exec("assert(table.concat({C_TradeSkillUI.GetCategories()}, ' ') == MiningCategories)")
        .unwrap();
    env.fire_on_update(0.016).unwrap();
    // Clean-room answer 232: Forever has no candidate line of Blacksmithing, so the child is 0.
    let line = if HAS_EXPANSION_WINDOW { 2907 } else { 0 };
    let changed = format!(
        "TRADE_SKILL_DATA_SOURCE_CHANGED false 164 {line};TRADE_SKILL_LIST_UPDATE false 164 {line}"
    );
    assert_eq!(take_data_source_log(&env), changed);
    env.fire_on_update(0.016).unwrap();
    assert_eq!(take_data_source_log(&env), "");
}

/// VERIFIED on Retail, PTR and Forever (clean-room answer 236, d): a favorite of the new profession
/// is accepted before `..._CHANGED`. INFERRED: the change sends the only list update.
#[cfg(modern_retail_api)]
#[test]
fn a_favorite_set_during_a_data_source_change_is_kept() {
    let env = env();
    switch_from_mining(&env);
    env.exec(
        r#"
        assert(C_TradeSkillUI.IsDataSourceChanging())
        C_TradeSkillUI.SetRecipeFavorite(2660, true)
        assert(C_TradeSkillUI.IsRecipeFavorite(2660))
        "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    let changing = take_data_source_log(&env);
    assert!(!changing.contains("TRADE_SKILL_LIST_UPDATE"), "{changing}");
    env.fire_on_update(0.016).unwrap();
    let changed = take_data_source_log(&env);
    let updates = changed.matches("TRADE_SKILL_LIST_UPDATE").count();
    assert_eq!(updates, 1, "{changed}");
    env.exec("assert(C_TradeSkillUI.IsRecipeFavorite(2660))")
        .unwrap();
}

/// INFERRED: a favorite of a profession that is not open sends no list update. Clean-room answer
/// 236, d: a recipe that the player's data does not have changes nothing, without an error.
#[cfg(modern_retail_api)]
#[test]
fn a_favorite_updates_only_the_list_of_its_profession() {
    let env = env();
    record_data_source(&env);
    env.exec(
        r#"
        assert(C_TradeSkillUI.OpenTradeSkill(186))
        TradeLog = {}
        C_TradeSkillUI.SetRecipeFavorite(2662, true)
        C_TradeSkillUI.SetRecipeFavorite(99999999, true)
        assert(C_TradeSkillUI.IsRecipeFavorite(2662))
        assert(select('#', C_TradeSkillUI.IsRecipeFavorite(99999999)) == 0)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    assert_eq!(take_data_source_log(&env), "");
    env.exec("assert(C_TradeSkillUI.OpenTradeSkill(164)); TradeLog = {}")
        .unwrap();
    env.exec("C_TradeSkillUI.SetRecipeFavorite(2662, false)")
        .unwrap();
    env.fire_on_update(0.016).unwrap();
    let own = take_data_source_log(&env);
    assert!(own.starts_with("TRADE_SKILL_LIST_UPDATE"), "{own}");
    env.exec(
        r#"
        A_Admin.UnlearnProfession(164)
        C_TradeSkillUI.SetRecipeFavorite(2660, true)
        assert(not C_TradeSkillUI.IsRecipeFavorite(2660))
        "#,
    )
    .unwrap();
}

/// Clean-room answer 230: the open profession gets the response only; an unknown recipe nothing.
#[cfg(modern_retail_api)]
#[test]
fn a_recipe_of_the_open_profession_only_sends_the_response() {
    let env = env();
    record_data_source(&env);
    env.exec("assert(C_TradeSkillUI.OpenTradeSkill(164)); TradeLog = {}")
        .unwrap();
    let line: i32 = env
        .eval("return C_TradeSkillUI.GetChildProfessionInfo().professionID")
        .unwrap();
    env.exec("C_TradeSkillUI.OpenRecipe(2662)").unwrap();
    let response = format!("OPEN_RECIPE_RESPONSE false 164 {line}");
    assert_eq!(take_data_source_log(&env), response);
    env.exec("C_TradeSkillUI.OpenRecipe(1)").unwrap();
    env.fire_on_update(0.016).unwrap();
    env.fire_on_update(0.016).unwrap();
    assert_eq!(take_data_source_log(&env), "");
}

/// INFERRED: a close drops the change that is not complete.
#[cfg(modern_retail_api)]
#[test]
fn a_close_ends_a_data_source_change() {
    let env = env();
    switch_from_mining(&env);
    env.exec("C_TradeSkillUI.CloseTradeSkill(); TradeLog = {}")
        .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.fire_on_update(0.016).unwrap();
    assert_eq!(take_data_source_log(&env), "");
    env.exec("assert(not C_TradeSkillUI.IsDataSourceChanging())")
        .unwrap();
}

/// VERIFIED on Retail (clean-room answer 231, Q1): from a window that is closed or was never open,
/// the handlers see the new profession and no child line. Q4: a close keeps the counter.
#[cfg(modern_retail_api)]
#[test]
fn a_closed_window_shows_no_child_line_until_the_change() {
    let env = env();
    env.exec(
        r#"
        TradeSeen = {}
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("TRADE_SKILL_SHOW")
        frame:RegisterEvent("OPEN_RECIPE_RESPONSE")
        frame:SetScript("OnEvent", function(_, event)
            local trade = C_TradeSkillUI
            local child = trade.GetChildProfessionInfo()
            assert(child.professionID == 0, event)
            assert(child.professionName == "" and child.expansionName == "", event)
            assert(child.profession == nil and child.parentProfessionID == nil, event)
            assert(child.parentProfessionName == nil, event)
            local base = trade.GetBaseProfessionInfo()
            TradeSeen[#TradeSeen + 1] = table.concat(
                { event, base.professionID, base.sourceCounter, child.sourceCounter }, " ")
        end)
        C_TradeSkillUI.OpenRecipe(2662)
        "#,
    )
    .unwrap();
    let seen = |env: &wow_ui_sim::lua_api::WowLuaEnv| -> String {
        env.eval("local log = table.concat(TradeSeen, ';'); TradeSeen = {}; return log")
            .unwrap()
    };
    assert_eq!(
        seen(&env),
        "TRADE_SKILL_SHOW 164 0 0;OPEN_RECIPE_RESPONSE 164 0 0"
    );
    env.fire_on_update(0.016).unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec("C_TradeSkillUI.CloseTradeSkill() C_TradeSkillUI.OpenRecipe(2662)")
        .unwrap();
    assert_eq!(
        seen(&env),
        "TRADE_SKILL_SHOW 164 1 0;OPEN_RECIPE_RESPONSE 164 1 0"
    );
}

/// VERIFIED on Retail (clean-room answer 231, Q4): one count for all data sources, from 0, which
/// goes up before the handlers of `..._CHANGED`. INFERRED: `OpenTradeSkill` counts one change.
#[cfg(modern_retail_api)]
#[test]
fn the_source_counter_counts_the_data_source_changes() {
    let env = env();
    env.exec(
        r#"
        local trade = C_TradeSkillUI
        -- The base table: without a child line (answer 232) the child table has the counter 0.
        local function counter() return trade.GetBaseProfessionInfo().sourceCounter end
        assert(counter() == 0)
        assert(trade.OpenTradeSkill(186) and counter() == 1)
        assert(trade.OpenTradeSkill(186) and counter() == 1, "the same data source")
        trade.CloseTradeSkill()
        local base = trade.GetBaseProfessionInfo()
        assert(base.sourceCounter == 0, "no profession is a failed lookup")
        assert(trade.OpenTradeSkill(186) and counter() == 2, "a close keeps the count")
        assert(trade.GetProfessionInfoBySkillLineID(999999).sourceCounter == 0)

        TradeSeen = {}
        local frame = CreateFrame("Frame")
        for _, event in ipairs({"TRADE_SKILL_DATA_SOURCE_CHANGING",
            "TRADE_SKILL_DATA_SOURCE_CHANGED", "TRADE_SKILL_LIST_UPDATE"}) do
            frame:RegisterEvent(event)
        end
        frame:SetScript("OnEvent", function(_, event)
            TradeSeen[#TradeSeen + 1] = event .. " " .. counter()
        end)
        trade.OpenRecipe(2660)
        assert(counter() == 2)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec(
        r#"
        local log = table.concat(TradeSeen, ";")
        assert(log == "TRADE_SKILL_DATA_SOURCE_CHANGING 2;TRADE_SKILL_DATA_SOURCE_CHANGED 3;"
            .. "TRADE_SKILL_LIST_UPDATE 3", log)
        C_TradeSkillUI.OpenRecipe(2662)
        assert(C_TradeSkillUI.GetBaseProfessionInfo().sourceCounter == 3, "the open profession")
        "#,
    )
    .unwrap();
}

/// VERIFIED on Retail (clean-room answer 231, Q3): an id that is no line of the current profession
/// changes nothing, saves nothing and is no error; an accepted line sends no event.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn only_a_line_of_the_current_profession_is_selected() {
    let env = env();
    env.exec(
        r#"
        local trade = C_TradeSkillUI
        local function child() return trade.GetChildProfessionInfo().professionID end
        trade.SetProfessionChildSkillLineID(2477)
        assert(trade.OpenTradeSkill(164))
        assert(child() == 2907, "no profession was open, so no line was saved: " .. child())

        TradeSeen = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("TRADE_SKILL_LIST_UPDATE")
        frame:SetScript("OnEvent", function() TradeSeen = TradeSeen + 1 end)
        for _, other in ipairs({2916, 164, 999999}) do
            trade.SetProfessionChildSkillLineID(other)
            assert(child() == 2907, other)
        end
        trade.SetProfessionChildSkillLineID(2477)
        assert(child() == 2477 and TradeSeen == 0)
        "#,
    )
    .unwrap();
}

/// VERIFIED on Retail (clean-room answer 231, Q3(d)): during a change the current profession is
/// the new one, and the change keeps the selected line.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_line_selected_during_a_change_stays() {
    let env = env();
    switch_from_mining(&env);
    env.exec(
        r#"
        local trade = C_TradeSkillUI
        trade.SetProfessionChildSkillLineID(2916)
        assert(trade.GetChildProfessionInfo().professionID == 2916, "the old data source")
        trade.SetProfessionChildSkillLineID(2872)
        assert(trade.GetChildProfessionInfo().professionID == 2872)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec("assert(C_TradeSkillUI.GetChildProfessionInfo().professionID == 2872)")
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_recipe_is_in_its_own_line_and_in_the_profession() {
    let env = env();
    env.exec(
        r#"
        local isIn = C_TradeSkillUI.IsRecipeInSkillLine
        assert(isIn(2660, 2477) and isIn(2660, 164) and not isIn(2660, 2907))
        assert(isIn(1229598, 2907) and isIn(1229598, 164) and not isIn(1229598, 2477))
        "#,
    )
    .unwrap();
}

/// Bit 1 of `TradeSkillCategory.Flags` gives the progress bar; the values are simulator ranks.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_flagged_category_has_the_rank_of_its_line() {
    let env = env();
    env.exec(
        r#"
        for _, row in ipairs({{2155, 80, 100}, {590, 300, 300}}) do
            local info = C_TradeSkillUI.GetCategoryInfo(row[1])
            assert(info.hasProgressBar and info.skillLineStartingRank == 0, info.name)
            assert(info.skillLineCurrentLevel == row[2] and info.skillLineMaxLevel == row[3], info.name)
        end
        local plain = C_TradeSkillUI.GetCategoryInfo(2227)
        assert(plain.hasProgressBar == false and plain.skillLineCurrentLevel == nil)
        "#,
    )
    .unwrap();
}

/// Clean-room answer 166: a line with a rank gives its first category if that one has the flag. The
/// first category of the lines 164 and 186 has no flag. The profession Mining has no recipes here,
/// so all its categories come from the lines.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_learned_line_adds_its_flagged_category() {
    let env = env();
    let list = |profession: i32| -> String {
        env.eval(&format!(
            "C_TradeSkillUI.OpenTradeSkill({profession}); \
             return table.concat({{C_TradeSkillUI.GetCategories()}}, ' ')"
        ))
        .unwrap()
    };
    let has = |list: &str, id: &str| list.split(' ').any(|listed| listed == id);

    let blacksmithing = list(164);
    assert!(has(&blacksmithing, "590"), "line 2477: {blacksmithing}");
    assert!(has(&blacksmithing, "2155"), "line 2907: {blacksmithing}");
    assert!(!has(&blacksmithing, "216"), "line 164: {blacksmithing}");
    assert_eq!(
        list(186),
        "1918 2164 1584 1320 1065 425 1068 1070 1072 1074 1076 1078"
    );

    let unlearned = LineRank {
        current: 0,
        maximum: 0,
    };
    for line in [2477, 2572] {
        let mut sim = env.state().borrow_mut();
        sim.crafting.skill_ranks.insert(line, unlearned);
    }
    let blacksmithing = list(164);
    assert!(!has(&blacksmithing, "590"), "no rank: {blacksmithing}");
    assert!(has(&blacksmithing, "589"), "a recipe root: {blacksmithing}");
    assert!(has(&blacksmithing, "2155"), "line 2907: {blacksmithing}");
    assert!(!has(&list(186), "1078"), "no rank in line 2572");
}

/// Grey at its rank: 450216. Line at its maximum: 2662. The other two can give a point.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn the_skill_up_filter_hides_recipes_without_a_skill_up() {
    let env = env();
    env.exec(
        r#"
        C_TradeSkillUI.SetOnlyShowSkillUpRecipes(true)
        local shown = {}
        for _, id in ipairs(C_TradeSkillUI.GetFilteredRecipeIDs()) do shown[id] = true end
        assert(shown[450224] and shown[1229598])
        assert(not shown[450216] and not shown[2662])
        "#,
    )
    .unwrap();
}

#[cfg(trade_skill_ui_api)]
#[test]
fn test_category_info_unknown() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_TradeSkillUI.GetCategoryInfo(9999) == nil")
        .unwrap();
    assert!(is_nil);
}

#[cfg(trade_skill_ui_api)]
#[test]
fn test_all_recipes_retrievable() {
    let env = env();
    let all_valid: bool = env
        .eval(
            "for _, id in ipairs(C_TradeSkillUI.GetAllRecipeIDs()) do \
                 local r = C_TradeSkillUI.GetRecipeInfo(id); \
                 if not r or not r.name or not r.learned then return false end \
             end; \
             return true",
        )
        .unwrap();
    assert!(all_valid);
}

#[cfg(trade_skill_ui_api)]
#[test]
fn test_recipe_schematic_has_a_slot_for_each_reagent() {
    let env = env();
    let (recipe, reagents, _) = MULTI_REAGENT_RECIPE;
    let count: i32 = env
        .eval(&format!(
            "return #C_TradeSkillUI.GetRecipeSchematic({recipe}).reagentSlotSchematics"
        ))
        .unwrap();
    assert_eq!(count, reagents.len() as i32);
}

/// The other clients do not load the file: their `Blizzard_FrameXMLUtil.toc` limits
/// `ProfessionsUtil.lua` to mainline, and Wrath has no such file.
#[cfg(modern_retail_api)]
#[test]
fn test_professions_util_resolves_basic_reagents_from_recipe_schematic() {
    test_timeout! {
        let env = crate::professions_api_helpers::professions_util::env();
        let (recipe, reagents, _) = MULTI_REAGENT_RECIPE;
        env.exec(&format!("RECIPE = {recipe}")).unwrap();
        let (count, reagent_ids): (i32, String) = env
            .eval(
                r#"
                local reagents = ProfessionsUtil.CreateRecipeReagentsForAllBasicReagents(RECIPE)
                local ids = {}
                for index, reagent in ipairs(reagents) do
                    ids[index] = tostring(reagent.itemID)
                end
                return #reagents, table.concat(ids, ",")
                "#,
            )
            .unwrap();

        let expected: Vec<String> = reagents.iter().map(|item| item.to_string()).collect();
        assert_eq!(count, reagents.len() as i32);
        assert_eq!(reagent_ids, expected.join(","));
    }
}

// The capture of Mists has no `TRACKED_RECIPE_UPDATE`.
#[cfg(all(trade_skill_ui_api, not(feature = "client-mists")))]
#[test]
fn test_set_recipe_tracked_updates_state_and_fires_event() {
    let env = env();

    env.eval::<()>(
        r#"
        __recipe_events = {}
        local f = CreateFrame("Frame")
        f:RegisterEvent("TRACKED_RECIPE_UPDATE")
        f:SetScript("OnEvent", function(_, _event, recipeID, tracked)
            __recipe_events[#__recipe_events + 1] = { id = recipeID, tracked = tracked }
        end)

        C_TradeSkillUI.SetRecipeTracked(450231, true, false)
        C_TradeSkillUI.SetRecipeTracked(450231, true, false)
        C_TradeSkillUI.SetRecipeTracked(450231, true, true)
        "#,
    )
    .unwrap();

    let state = env.state().borrow();
    assert_eq!(state.tracked_recipes.list(false), &[450231]);
    assert_eq!(state.tracked_recipes.list(true), &[450231]);
    drop(state);

    let count: i64 = env.eval("return #__recipe_events").unwrap();
    assert_eq!(count, 2, "only real state changes should fire");

    let (id1, tracked1): (i64, bool) = env
        .eval("return __recipe_events[1].id, __recipe_events[1].tracked")
        .unwrap();
    assert_eq!(id1, 450231);
    assert!(tracked1);

    let (id2, tracked2): (i64, bool) = env
        .eval("return __recipe_events[2].id, __recipe_events[2].tracked")
        .unwrap();
    assert_eq!(id2, 450231);
    assert!(tracked2);
}

#[cfg(trade_skill_ui_api)]
#[test]
fn test_get_recipes_tracked_returns_lua_lists_per_bucket() {
    let env = env();

    let (normal_len, normal_ids, recraft_len, recraft_ids): (i32, String, i32, String) = env
        .eval(
            r#"
            C_TradeSkillUI.SetRecipeTracked(450231, true, false)
            C_TradeSkillUI.SetRecipeTracked(450234, true, false)
            C_TradeSkillUI.SetRecipeTracked(200001, true, true)

            local normal = C_TradeSkillUI.GetRecipesTracked(false)
            local recraft = C_TradeSkillUI.GetRecipesTracked(true)

            local function join_ids(list)
                local out = {}
                for _, recipeID in ipairs(list) do
                    out[#out + 1] = tostring(recipeID)
                end
                return table.concat(out, ",")
            end

            return #normal, join_ids(normal), #recraft, join_ids(recraft)
            "#,
        )
        .unwrap();

    assert_eq!(normal_len, 2);
    assert_eq!(normal_ids, "450231,450234");
    assert_eq!(recraft_len, 1);
    assert_eq!(recraft_ids, "200001");
}

#[cfg(trade_skill_ui_api)]
#[test]
fn test_is_recipe_tracked_returns_membership_per_bucket() {
    let env = env();

    let (before_normal, before_recraft, after_normal, after_recraft, other_recipe): (
        bool,
        bool,
        bool,
        bool,
        bool,
    ) = env
        .eval(
            r#"
            local beforeNormal = C_TradeSkillUI.IsRecipeTracked(450231, false)
            local beforeRecraft = C_TradeSkillUI.IsRecipeTracked(450231, true)

            C_TradeSkillUI.SetRecipeTracked(450231, true, true)

            local afterNormal = C_TradeSkillUI.IsRecipeTracked(450231, false)
            local afterRecraft = C_TradeSkillUI.IsRecipeTracked(450231, true)
            local otherRecipe = C_TradeSkillUI.IsRecipeTracked(200001, true)

            return beforeNormal, beforeRecraft, afterNormal, afterRecraft, otherRecipe
            "#,
        )
        .unwrap();

    assert!(!before_normal);
    assert!(!before_recraft);
    assert!(!after_normal);
    assert!(after_recraft);
    assert!(!other_recipe);
}

/// The gear line of the Skinning Knife. VERIFIED on Retail (clean-room answer 271): class 19,
/// subclass 10 is Skinning, and the player needs a skill value above 0.
#[cfg(feature = "client-retail")]
#[test]
fn skill_line_for_gear_needs_the_skill_of_the_player() {
    use wow_ui_sim::c_api::profession_spec_inputs::SkillRank;
    let env = env();
    let knife = |env: &wow_ui_sim::lua_api::WowLuaEnv| -> (i32, Option<i32>) {
        env.eval(
            "return select('#', C_TradeSkillUI.GetSkillLineForGear(7005)), \
             C_TradeSkillUI.GetSkillLineForGear(7005)",
        )
        .unwrap()
    };
    assert_eq!(knife(&env), (1, None), "without Skinning");
    let set_skinning = |current| {
        let mut sim = env.state().borrow_mut();
        let ranks = &mut sim.profession_spec_inputs.related_skill_ranks;
        ranks.insert(393, SkillRank { current, bonus: 0 });
    };
    set_skinning(1);
    assert_eq!(knife(&env), (1, Some(393)), "with Skinning");
    env.exec(
        "assert(C_TradeSkillUI.GetSkillLineForGear('item:7005') == 393); \
         assert(C_TradeSkillUI.GetSkillLineForGear(159) == nil)",
    )
    .unwrap();
    set_skinning(0);
    assert_eq!(knife(&env), (1, None), "Skinning with the value 0");
}

#[cfg(feature = "client-retail")]
#[test]
fn skill_line_for_gear_refuses_an_argument_that_is_no_item_info() {
    env()
        .exec(
            r#"
            local usage = "Usage: local skillLineID = C_TradeSkillUI.GetSkillLineForGear(itemInfo)"
            local function refused(...)
                local ok, message = pcall(C_TradeSkillUI.GetSkillLineForGear, ...)
                assert(not ok and message:find(usage, 1, true), tostring(message))
            end
            refused()
            refused(nil)
            refused(true)
            refused({ bagID = 0, slotIndex = 1 })
            "#,
        )
        .unwrap();
}

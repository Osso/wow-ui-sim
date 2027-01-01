//! The original trade skill and craft windows of the client list the known
//! recipes and create items from the bags. Recipes are the DB2 rows of each
//! client for Blacksmithing and Enchanting.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::cast_completion::tick_casting;
use wow_ui_sim::lua_api::state::BagItem;

const BLACKSMITHING_SPELL: u32 = 2018;
const ENCHANTING_SPELL: u32 = 7411;
const BLACKSMITH_HAMMER: u32 = 5956;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
const RUNED_COPPER_ROD: u32 = 6218;
const COPPER_BAR: u32 = 2840;
const FINE_THREAD: u32 = 2321;
const ROUGH_GRINDING_STONE: u32 = 3470;
const RUNED_COPPER_PANTS: u32 = 3473;
const STRANGE_DUST: u32 = 10940;
/// Reagents of Runed Copper Pants, an orange recipe at skill 80.
const PANTS_REAGENTS: [(u32, i32); 3] =
    [(COPPER_BAR, 8), (FINE_THREAD, 2), (ROUGH_GRINDING_STONE, 3)];
/// Known Blacksmithing recipes and their item subclasses.
const BLACKSMITHING_RECIPES: u32 = if cfg!(feature = "client-wrath") {
    20
} else {
    22
};
const BLACKSMITHING_HEADERS: u32 = if cfg!(feature = "client-wrath") { 7 } else { 6 };
const BLACKSMITHING_ROWS: u32 = BLACKSMITHING_RECIPES + BLACKSMITHING_HEADERS;

fn open_window(spell: u32, bags: &[(u32, i32)]) -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    {
        let mut sim = env.state().borrow_mut();
        sim.lua_errors.clear();
        sim.bag_items.clear();
        for (slot, &(item_id, stack_count)) in (1..).zip(bags) {
            sim.bag_items.insert((0, slot), stack(item_id, stack_count));
        }
    }
    run(
        &env,
        &format!("A_Admin.SetManualClock(100) CastSpellByID({spell})"),
    );
    env
}

/// End the cast that runs; the longest recipe here needs five seconds.
fn finish_cast(env: &WowLuaEnv) {
    run(env, "A_Admin.AdvanceTime(6)");
    tick_casting(env);
}

fn stack(item_id: u32, stack_count: i32) -> BagItem {
    BagItem {
        item_id,
        stack_count,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
        owned_identity: None,
    }
}

fn carried(env: &WowLuaEnv, item_id: u32) -> i32 {
    let sim = env.state().borrow();
    sim.bag_items
        .values()
        .filter(|slot| slot.item_id == item_id)
        .map(|slot| slot.stack_count)
        .sum()
}

/// Run Lua with `tradeRow(name)` and `craftRow(name)` row lookups.
fn run(env: &WowLuaEnv, lua: &str) {
    let helpers = r#"
        local function tradeRow(name)
            for index = 1, GetNumTradeSkills() do
                if GetTradeSkillInfo(index) == name then return index end
            end
            error("no trade skill row " .. name)
        end
        local function craftRow(name)
            for index = 1, GetNumCrafts() do
                if GetCraftInfo(index) == name then return index end
            end
            error("no craft row " .. name)
        end
    "#;
    env.exec(&format!("{helpers}\n{lua}"))
        .unwrap_or_else(|error| panic!("{error}"));
}

fn assert_no_lua_errors(env: &WowLuaEnv) {
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "{errors:?}");
}

/// `GetItemInfo` knows the items of the client's own profession table.
#[test]
fn profession_items_have_item_info() {
    let env = WowLuaEnv::new().unwrap();
    let location = if cfg!(feature = "client-wrath") {
        ""
    } else {
        "INVTYPE_NON_EQUIP_IGNORE"
    };
    run(
        &env,
        &format!(
            r#"
        local name, _, quality, level, required, _, _, stack, slot, _, price = GetItemInfo(2589)
        assert(name == "Linen Cloth" and quality == 1 and level == 5 and required == 0, name)
        assert(stack == 20 and slot == "{location}" and price == 13, tostring(price))
        "#
        ),
    );
}

#[test]
fn blacksmithing_lists_the_known_recipes_under_subclass_headers() {
    let env = open_window(BLACKSMITHING_SPELL, &[]);
    run(
        &env,
        &format!(
            r#"
            assert(TradeSkillFrame:IsVisible(), "trade skill window opens")
            assert(TradeSkillFrameTitleText:GetText():find("Blacksmithing", 1, true))
            assert(TradeSkillRankFrameSkillRank:GetText() == "80/150")
            assert(GetNumTradeSkills() == {BLACKSMITHING_ROWS}, GetNumTradeSkills())
            local name, kind = GetTradeSkillInfo(1)
            assert(name == "Axe" and kind == "header")
            assert(TradeSkillSkill1:GetText():find("Axe", 1, true))
            assert(GetTradeSkillInfo(2) == "Copper Battle Axe")

            TradeSkillCollapseAllButton:Click()
            assert(GetNumTradeSkills() == {BLACKSMITHING_HEADERS}, GetNumTradeSkills())
            TradeSkillCollapseAllButton:Click()
            assert(GetNumTradeSkills() == {BLACKSMITHING_ROWS})
        "#
        ),
    );
    assert_no_lua_errors(&env);
}

#[test]
fn creating_an_orange_item_uses_reagents_and_raises_the_skill() {
    let mut bags = PANTS_REAGENTS.to_vec();
    bags.push((BLACKSMITH_HAMMER, 1));
    let env = open_window(BLACKSMITHING_SPELL, &bags);
    run(
        &env,
        r#"
        local events = {}
        local watcher = CreateFrame("Frame")
        for _, event in ipairs({ "BAG_UPDATE", "SKILL_LINES_CHANGED" }) do
            watcher:RegisterEvent(event)
        end
        watcher:SetScript("OnEvent", function(_, event) events[event] = true end)

        TradeSkillFrame_SetSelection(tradeRow("Runed Copper Pants"))
        assert(TradeSkillSkillName:GetText() == "Runed Copper Pants")
        TradeSkillCreateButton:Click()
        assert(UnitCastingInfo("player") == "Runed Copper Pants", "the cast runs")
        assert(TradeSkillRankFrameSkillRank:GetText() == "80/150")
        craftEvents = events
    "#,
    );
    assert_eq!(carried(&env, COPPER_BAR), 8);
    finish_cast(&env);
    run(
        &env,
        r#"
        assert(TradeSkillRankFrameSkillRank:GetText() == "81/150")
        assert(craftEvents.BAG_UPDATE and craftEvents.SKILL_LINES_CHANGED)
    "#,
    );
    assert_eq!(carried(&env, RUNED_COPPER_PANTS), 1);
    assert_eq!(carried(&env, COPPER_BAR), 0);
    assert_eq!(carried(&env, FINE_THREAD), 0);
    assert_eq!(carried(&env, BLACKSMITH_HAMMER), 1);
    assert_no_lua_errors(&env);
}

/// Only the Vanilla recipes name the Blacksmith Hammer as a tool.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
#[test]
fn creating_without_the_tool_reports_it_and_keeps_the_reagents() {
    let env = open_window(BLACKSMITHING_SPELL, &PANTS_REAGENTS);
    run(
        &env,
        r#"
        local number, message
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("UI_ERROR_MESSAGE")
        watcher:SetScript("OnEvent", function(_, _, ...) number, message = ... end)

        TradeSkillFrame_SetSelection(tradeRow("Runed Copper Pants"))
        TradeSkillCreateButton:Click()
        assert(message == "Requires Blacksmith Hammer", tostring(message))
        assert(number == LE_GAME_ERR_SPELL_FAILED_TOTEMS, tostring(number))
    "#,
    );
    assert_eq!(carried(&env, COPPER_BAR), 8);
    assert_eq!(carried(&env, RUNED_COPPER_PANTS), 0);
    assert_no_lua_errors(&env);
}

/// Container 5 is the first bank bag: its stacks are not reagents.
#[test]
fn reagents_in_the_first_bank_bag_are_not_counted_or_used() {
    let env = open_window(BLACKSMITHING_SPELL, &[(BLACKSMITH_HAMMER, 1)]);
    for (slot, &(item_id, stack_count)) in (1..).zip(&PANTS_REAGENTS) {
        let mut sim = env.state().borrow_mut();
        sim.bag_items.insert((5, slot), stack(item_id, stack_count));
    }
    run(
        &env,
        r#"
        local index = tradeRow("Runed Copper Pants")
        TradeSkillFrame_SetSelection(index)
        local _, _, _, inBags = GetTradeSkillReagentInfo(index, 1)
        assert(inBags == 0, inBags)
        DoTradeSkill(index)
    "#,
    );
    assert_eq!(carried(&env, COPPER_BAR), 8);
    assert_eq!(carried(&env, RUNED_COPPER_PANTS), 0);
    assert_no_lua_errors(&env);
}

#[test]
fn a_crafted_item_does_not_stack_in_the_first_bank_bag() {
    let mut bags = PANTS_REAGENTS.to_vec();
    bags.push((BLACKSMITH_HAMMER, 1));
    let env = open_window(BLACKSMITHING_SPELL, &bags);
    env.state()
        .borrow_mut()
        .bag_items
        .insert((5, 1), stack(RUNED_COPPER_PANTS, 1));
    run(&env, r#"DoTradeSkill(tradeRow("Runed Copper Pants"))"#);
    finish_cast(&env);
    assert_eq!(env.state().borrow().bag_items[&(5, 1)].stack_count, 1);
    assert_eq!(carried(&env, RUNED_COPPER_PANTS), 2);
    assert_no_lua_errors(&env);
}

#[test]
fn a_crafted_stack_respects_the_limit() {
    const ROUGH_STONE: u32 = 2835;
    let bags = [
        (ROUGH_GRINDING_STONE, 1),
        (ROUGH_STONE, 4),
        (BLACKSMITH_HAMMER, 1),
    ];
    let env = open_window(BLACKSMITHING_SPELL, &bags);
    let limit = {
        let mut sim = env.state().borrow_mut();
        let limit = sim.item_info(ROUGH_GRINDING_STONE).unwrap().stackable as i32;
        sim.bag_items.get_mut(&(0, 1)).unwrap().stack_count = limit - 1;
        limit
    };
    run(&env, r#"DoTradeSkill(tradeRow("Rough Grinding Stone"), 2)"#);
    finish_cast(&env);
    finish_cast(&env);
    assert_eq!(env.state().borrow().bag_items[&(0, 1)].stack_count, limit);
    assert_eq!(carried(&env, ROUGH_GRINDING_STONE), limit + 1);
    assert_no_lua_errors(&env);
}

/// The refusal and its error are INFERRED (spec bag-placement).
#[test]
fn a_craft_without_room_shows_the_inventory_error() {
    let mut bags = PANTS_REAGENTS.to_vec();
    bags.push((BLACKSMITH_HAMMER, 1));
    let env = open_window(BLACKSMITHING_SPELL, &bags);
    {
        let mut sim = env.state().borrow_mut();
        let sim = &mut *sim;
        for bag in 0..=4 {
            let last_slot = sim.bag_info.get(&bag).map_or(0, |info| info.num_slots);
            for slot in 1..=last_slot {
                let filler = stack(BLACKSMITH_HAMMER, 1);
                sim.bag_items.entry((bag, slot)).or_insert(filler);
            }
        }
    }
    run(
        &env,
        r##"
        InventoryErrors = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("UI_ERROR_MESSAGE")
        frame:SetScript("OnEvent", function(_, _, ...)
            assert(select(select("#", ...), ...) == ERR_INV_FULL)
            InventoryErrors = InventoryErrors + 1
        end)
        DoTradeSkill(tradeRow("Runed Copper Pants"))
        "##,
    );
    assert_eq!(env.eval::<i32>("return InventoryErrors").unwrap(), 1);
    assert_eq!(carried(&env, RUNED_COPPER_PANTS), 0);
    assert_eq!(carried(&env, COPPER_BAR), 8);
    assert_no_lua_errors(&env);
}

#[test]
fn trade_skill_tooltips_show_the_product_and_its_reagents() {
    let env = open_window(BLACKSMITHING_SPELL, &[]);
    run(
        &env,
        r#"
        TradeSkillFrame_SetSelection(tradeRow("Runed Copper Pants"))
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetTradeSkillItem(TradeSkillFrame.selectedSkill)
        assert(GameTooltipTextLeft1:GetText() == "Runed Copper Pants")
        GameTooltip:SetTradeSkillItem(TradeSkillFrame.selectedSkill, 1)
        assert(GameTooltipTextLeft1:GetText() == "Copper Bar")
    "#,
    );
    assert_no_lua_errors(&env);
}

#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
const ENCHANTMENTS: u32 = 10;

/// Vanilla and TBC show enchanting in the CraftFrame.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
#[test]
fn enchanting_opens_the_craft_window_and_enchants() {
    let env = open_window(
        ENCHANTING_SPELL,
        &[(STRANGE_DUST, 3), (RUNED_COPPER_ROD, 1)],
    );
    run(
        &env,
        &format!(
            r#"
            assert(CraftFrame:IsVisible(), "craft window opens")
            assert(CraftFrameTitleText:GetText() == "Enchanting")
            assert(CraftRankFrameSkillRank:GetText() == "80/150")
            assert(GetNumCrafts() == {ENCHANTMENTS}, GetNumCrafts())

            CraftFrame_SetSelection(craftRow("Enchant Bracer - Minor Stamina"))
            assert(CraftName:GetText() == "Enchant Bracer - Minor Stamina")
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            GameTooltip:SetCraftSpell(GetCraftSelectionIndex())
            assert(GameTooltipTextLeft1:GetText() == "Enchant Bracer - Minor Stamina")
            GameTooltip:SetCraftItem(GetCraftSelectionIndex(), 1)
            assert(GameTooltipTextLeft1:GetText() == "Strange Dust")

            CraftCreateButton:Click()
        "#
        ),
    );
    finish_cast(&env);
    run(
        &env,
        r#"assert(CraftRankFrameSkillRank:GetText() == "81/150")"#,
    );
    assert_eq!(carried(&env, STRANGE_DUST), 0);
    assert_no_lua_errors(&env);
}

/// Wrath shows enchanting in the TradeSkillFrame.
#[cfg(feature = "client-wrath")]
#[test]
fn enchanting_opens_the_trade_skill_window_and_enchants() {
    let env = open_window(ENCHANTING_SPELL, &[(STRANGE_DUST, 3)]);
    run(
        &env,
        r#"
        assert(TradeSkillFrame:IsVisible(), "trade skill window opens")
        assert(TradeSkillFrameTitleText:GetText():find("Enchanting", 1, true))
        TradeSkillFrame_SetSelection(tradeRow("Enchant Bracer - Minor Stamina"))
        TradeSkillCreateButton:Click()
    "#,
    );
    finish_cast(&env);
    run(
        &env,
        r#"assert(TradeSkillRankFrameSkillRank:GetText() == "81/150")"#,
    );
    assert_eq!(carried(&env, STRANGE_DUST), 0);
    assert_no_lua_errors(&env);
}

/// The profession trainer, with `money` copper and `selectService(name)`.
fn open_trainer(env: &WowLuaEnv, money: i64) {
    env.state().borrow_mut().player.money = money;
    run(
        env,
        r#"
        A_Admin.OpenTrainer("Blacksmithing")
        assert(ClassTrainerFrame:IsVisible(), "trainer window opens")
        function selectService(name)
            for index = 1, GetNumTrainerServices() do
                if GetTrainerServiceInfo(index) == name then
                    ClassTrainerFrame.showSkillDetails = 1
                    ClassTrainer_SetSelection(index)
                    ClassTrainerFrame_Update()
                    return
                end
            end
            error("no trainer service " .. name)
        end
    "#,
    );
}

/// The stock button asks with its legacy slot. General holds the profession spells there,
/// `C_SpellBook` has them in tabs of their own.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
#[test]
fn the_open_profession_checks_only_its_spell_book_slot() {
    let env = open_window(BLACKSMITHING_SPELL, &[]);
    run(&env, "ToggleSpellBook('spell')");
    run(
        &env,
        r#"
        smithing = nil
        local _, _, _, count = GetSpellTabInfo(1)
        for slot = 1, count do
            local own = GetSpellBookItemName(slot, "spell") == "Blacksmithing"
            smithing = own and slot or smithing
            assert(IsSelectedSpellBookItem(slot, "spell") == own, slot)
        end
        for _ = 2, math.ceil(assert(smithing) / SPELLS_PER_PAGE) do
            SpellBookNextPageButton:Click()
        end
        function checked()
            local names = {}
            for index = 1, SPELLS_PER_PAGE do
                if _G["SpellButton" .. index]:GetChecked() then
                    table.insert(names, _G["SpellButton" .. index .. "SpellName"]:GetText())
                end
            end
            return table.concat(names, ",")
        end
        assert(TradeSkillFrame:IsVisible(), "the window stays open")
        assert(checked() == "Blacksmithing", checked())
        for index = 1, SPELLS_PER_PAGE do
            if _G["SpellButton" .. index .. "SpellName"]:GetText() == "Blacksmithing" then
                _G["SpellButton" .. index]:Click()
            end
        end
        assert(checked() == "Blacksmithing", checked())
        CloseTradeSkill()
        assert(checked() == "", checked())
    "#,
    );
    assert_no_lua_errors(&env);
}

#[test]
fn trainer_teaches_a_recipe_for_money() {
    let env = open_window(BLACKSMITHING_SPELL, &[]);
    run(&env, "recipes = GetNumTradeSkills()");
    open_trainer(&env, 10_000);
    run(
        &env,
        r#"
        selectService("Runed Copper Belt")
        assert(ClassTrainerSkillName:GetText() == "Runed Copper Belt")
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetTrainerService(GetTrainerSelectionIndex())
        assert(GameTooltipTextLeft1:GetText() == "Runed Copper Belt")
        ClassTrainerTrainButton:Click()
        for index = 1, GetNumTrainerServices() do
            assert(GetTrainerServiceInfo(index) ~= "Runed Copper Belt", "learned services are hidden")
        end
        HideUIPanel(ClassTrainerFrame)
        CastSpellByID(2018)
        assert(GetNumTradeSkills() == recipes + 1, "the recipe is known")
        tradeRow("Runed Copper Belt")
    "#,
    );
    // Required skill 80 at ten copper each.
    assert_eq!(env.state().borrow().player.money, 10_000 - 800);
    assert_no_lua_errors(&env);
}

#[test]
fn trainer_refuses_a_service_above_the_skill_or_the_money() {
    let env = open_window(BLACKSMITHING_SPELL, &[]);
    open_trainer(&env, 0);
    run(
        &env,
        r#"
        selectService("Rough Bronze Boots")
        assert(ClassTrainerSkillRequirements:GetText():find("95", 1, true))
        -- IsEnabled is a boolean, or 0 and 1 on Wrath.
        local function disabled()
            local enabled = ClassTrainerTrainButton:IsEnabled()
            return enabled == false or enabled == 0
        end
        assert(disabled(), "skill too low")
        selectService("Runed Copper Belt")
        assert(disabled(), "no money")
        BuyTrainerService(GetTrainerSelectionIndex())
        selectService("Runed Copper Belt")
    "#,
    );
    assert_eq!(env.state().borrow().player.money, 0);
    assert_no_lua_errors(&env);
}

#[test]
fn trainer_headers_collapse_and_expand() {
    let env = open_window(BLACKSMITHING_SPELL, &[]);
    open_trainer(&env, 10_000);
    run(
        &env,
        r#"
        local rows = GetNumTrainerServices()
        local name, _, kind = GetTrainerServiceInfo(1)
        assert(name and kind == "header")
        ClassTrainerCollapseAllButton:Click()
        assert(GetNumTrainerServices() < rows)
        for index = 1, GetNumTrainerServices() do
            assert(select(3, GetTrainerServiceInfo(index)) == "header")
        end
        ClassTrainerCollapseAllButton:Click()
        assert(GetNumTrainerServices() == rows)
    "#,
    );
    assert_no_lua_errors(&env);
}

/// The default book lists the spells of the default professions, and its stock buttons open the
/// stock windows. Mining (2575) is not in the book.
#[cfg(not(feature = "client-mists"))]
#[test]
fn the_book_buttons_of_the_default_professions_open_their_windows() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    env.state().borrow_mut().lua_errors.clear();
    run(
        &env,
        r#"
        local function buttonInBook(name)
            if not SpellBookFrame:IsShown() then ToggleSpellBook("spell") end
            SpellBookSkillLineTab1:Click()
            for _ = 1, 10 do SpellBookPrevPageButton:Click() end
            for _ = 1, 10 do
                for index = 1, SPELLS_PER_PAGE do
                    local text = _G["SpellButton" .. index .. "SpellName"]
                    if text:IsVisible() and text:GetText() == name then
                        return _G["SpellButton" .. index]
                    end
                end
                SpellBookNextPageButton:Click()
            end
        end
        for spell, line in pairs({ Blacksmithing = "Blacksmithing", Smelting = "Mining" }) do
            assert(buttonInBook(spell), spell .. " is in the book"):Click()
            assert(TradeSkillFrame and TradeSkillFrame:IsVisible(), spell .. " opens the window")
            assert(GetTradeSkillLine() == line, GetTradeSkillLine())
            CloseTradeSkill()
        end
        assert(not buttonInBook("Mining"))
        A_Admin.UnlearnProfession(164)
        assert(not buttonInBook("Blacksmithing"), "an unlearned profession")
        "#,
    );
    assert_no_lua_errors(&env);
}

/// Smelting (2656) opens the window of Mining; Mining (2575) finds ore and opens none.
#[test]
fn smelting_opens_the_mining_window_and_smelts() {
    const COPPER_ORE: u32 = 2770;
    let env = open_window(2656, &[(COPPER_ORE, 2)]);
    run(
        &env,
        r#"
        assert(TradeSkillFrame:IsVisible(), "Smelting opens the window")
        assert(GetTradeSkillLine() == "Mining", GetTradeSkillLine())
        DoTradeSkill(tradeRow("Smelt Copper"), 2)
        "#,
    );
    finish_cast(&env);
    assert_eq!(carried(&env, COPPER_BAR), 1);
    finish_cast(&env);
    assert_eq!(carried(&env, COPPER_BAR), 2);
    assert_eq!(carried(&env, COPPER_ORE), 0);
    run(
        &env,
        r#"
        CloseTradeSkill()
        CastSpellByID(2575)
        assert(not TradeSkillFrame:IsVisible(), "Mining opens no window")
        "#,
    );
    assert_no_lua_errors(&env);
}

/// The unlearn button of the skill window passes a row of the list.
#[test]
fn the_skill_window_unlearns_the_selected_profession() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    env.state().borrow_mut().populate_shipped_scenario();
    env.state().borrow_mut().lua_errors.clear();
    run(
        &env,
        r#"
        ToggleCharacter("SkillFrame")
        assert(GetSkillLineInfo(1) == "Professions", GetSkillLineInfo(1))
        assert(GetSkillLineInfo(2) == "Blacksmithing", GetSkillLineInfo(2))
        local name, _, _, rank, _, _, maxRank, isAbandonable = GetSkillLineInfo(3)
        assert(name == "Mining" and isAbandonable, name)
        assert(rank == 90 and maxRank == 150, rank .. " of " .. maxRank)
        local events = {}
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("SKILL_LINES_CHANGED")
        watcher:RegisterEvent("SPELLS_CHANGED")
        watcher:SetScript("OnEvent", function(_, event) table.insert(events, event) end)
        SkillRankFrame3Border:Click()
        SkillDetailStatusBarUnlearnButton:Click()
        assert(StaticPopup1:IsVisible(), "the dialog asks")
        StaticPopup1Button1:Click()
        local fired = table.concat(events, ",")
        assert(fired == "SKILL_LINES_CHANGED,SPELLS_CHANGED", fired)
        assert(GetSkillLineInfo(2) == "Blacksmithing", "the other profession stays")
        assert(GetSkillLineInfo(3) == "Weapon Skills", GetSkillLineInfo(3))
        assert(not IsSpellKnown(2656), "Smelting is gone")
        AbandonSkill(2)
        assert(GetSkillLineInfo(1) == "Weapon Skills", "the header goes with the last one")
        "#,
    );
    assert_no_lua_errors(&env);
}

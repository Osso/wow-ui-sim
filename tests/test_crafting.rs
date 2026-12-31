//! Tests for the SimState-backed crafting surface.
//!
//! Each client has its own recipe list, so the tests use `CRAFTED_RECIPE`.

use crate::common::player_cast::PLAYER_CAST_LUA;
use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().unwrap()
}

/// Lua helper: count total stack_count for a given item_id across bag 0 (backpack).
/// AddBagItem uses bag 0 in these tests so slots are accessible via C_Container.
const COUNT_ITEM: &str = r#"
local function count_item(item_id)
    local total = 0
    for slot = 1, C_Container.GetContainerNumSlots(0) do
        local info = C_Container.GetContainerItemInfo(0, slot)
        if info and info.itemID == item_id then
            total = total + (info.stackCount or 0)
        end
    end
    return total
end
"#;

/// `AbandonProfession(skillLine)`. The skill window of Wrath gives `AbandonSkill` a row of its list
/// (`wrath/FrameXML/StaticPopup.lua:2179`).
#[cfg(trade_skill_ui_api)]
const ABANDON_LUA: &str = if cfg!(any(feature = "client-ptr", feature = "client-wowforever")) {
    "AbandonProfession = C_SkillInfo.AbandonSkill"
} else if cfg!(feature = "client-wrath") {
    r#"
    function AbandonProfession(skillLine)
        assert(skillLine == 164)
        for row = 1, GetNumSkillLines() do
            if GetSkillLineInfo(row) == "Blacksmithing" then return AbandonSkill(row) end
        end
        error("no row for Blacksmithing")
    end
    "#
} else {
    "AbandonProfession = AbandonSkill"
};

/// The rows of the Wrath skill window come from the scenario data.
#[cfg(trade_skill_ui_api)]
fn env_with_abandon() -> WowLuaEnv {
    let env = env();
    #[cfg(feature = "client-wrath")]
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(ABANDON_LUA).unwrap();
    env
}

/// A recipe of the client with two reagents, its output item, the item name and the reagents.
const CRAFTED_RECIPE: (i32, u32, &str, [(u32, i32); 2]) =
    if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        (
            450224,
            222433,
            "Everforged Helm",
            [(222423, 6), (222426, 12)],
        )
    } else {
        (3323, 3472, "Runed Copper Gauntlets", [(2840, 8), (3470, 2)])
    };

/// Lua helpers for `CRAFTED_RECIPE`. `add_reagents` puts the reagents of some crafts into the
/// backpack from slot 1, and `reagents_left` counts them.
fn crafted_recipe_lua() -> String {
    let (recipe, output, _, [(first, first_count), (second, second_count)]) = CRAFTED_RECIPE;
    format!(
        r#"
        {COUNT_ITEM}
        local RECIPE, OUTPUT = {recipe}, {output}
        local REAGENTS = {{{{{first}, {first_count}}}, {{{second}, {second_count}}}}}
        local function add_reagents(crafts)
            for slot, reagent in ipairs(REAGENTS) do
                A_Admin.AddBagItem(0, slot, reagent[1], reagent[2] * crafts)
            end
        end
        local function reagents_left()
            local total = 0
            for _, reagent in ipairs(REAGENTS) do total = total + count_item(reagent[1]) end
            return total
        end
        "#
    )
}

#[cfg(trade_skill_ui_api)]
#[test]
fn selected_profession_round_trips_through_admin_and_c_trade_skill_ui() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.SetSelectedProfession(164)
            local info = C_TradeSkillUI.GetChildProfessionInfo()
            if info == nil then return "nil_info" end
            if info.professionID ~= 164 then
                return "professionID=" .. tostring(info.professionID)
            end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "SetSelectedProfession(164) should be visible via GetChildProfessionInfo: {result}"
    );
}

#[cfg(trade_skill_ui_api)]
#[test]
#[cfg(not(modern_retail_api))]
fn learning_a_recipe_makes_it_visible_via_is_recipe_learned() {
    let env = env();
    let (recipe, ..) = CRAFTED_RECIPE;
    env.exec(&format!("CRAFTED_RECIPE = {recipe}")).unwrap();
    let result: String = env
        .eval(
            r#"
            local id = CRAFTED_RECIPE
            if C_TradeSkillUI.IsRecipeLearned(id) ~= true then
                return "initial_not_true"
            end
            A_Admin.UnlearnRecipe(id)
            if C_TradeSkillUI.IsRecipeLearned(id) ~= false then
                return "after_unlearn_not_false"
            end
            A_Admin.LearnRecipe(id)
            if C_TradeSkillUI.IsRecipeLearned(id) ~= true then
                return "after_learn_not_true"
            end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "LearnRecipe/UnlearnRecipe round-trip: {result}"
    );
}

#[cfg(trade_skill_ui_api)]
#[test]
fn craftable_count_is_zero_when_reagents_missing() {
    let env = env();
    let result: bool = env
        .eval(&format!(
            r#"
            {}
            A_Admin.ClearBags()
            return C_TradeSkillUI.GetCraftableCount(RECIPE) > 0
            "#,
            crafted_recipe_lua()
        ))
        .unwrap();
    assert!(!result, "GetCraftableCount should be false with empty bags");
}

#[cfg(trade_skill_ui_api)]
#[test]
fn craftable_count_is_positive_when_all_reagents_present() {
    let env = env();
    let result: bool = env
        .eval(&format!(
            r#"
            {}
            A_Admin.ClearBags()
            add_reagents(1)
            return C_TradeSkillUI.GetCraftableCount(RECIPE) > 0
            "#,
            crafted_recipe_lua()
        ))
        .unwrap();
    assert!(
        result,
        "GetCraftableCount should be true when all reagents present"
    );
}

#[cfg(trade_skill_ui_api)]
#[test]
fn craftable_count_is_one_with_reagents_for_one_craft() {
    let env = env();
    let result: String = env
        .eval(&format!(
            r#"
            {}
            A_Admin.ClearBags()
            add_reagents(1)
            local one = C_TradeSkillUI.GetCraftableCount(RECIPE) >= 1
            local two = C_TradeSkillUI.GetCraftableCount(RECIPE) >= 2
            if one ~= true then return "one=" .. tostring(one) end
            if two ~= false then return "two=" .. tostring(two) end
            return "ok"
            "#,
            crafted_recipe_lua()
        ))
        .unwrap();
    assert_eq!(result, "ok", "GetCraftableCount with count arg: {result}");
}

#[cfg(trade_skill_ui_api)]
#[test]
fn craft_recipe_consumes_reagents_and_adds_output() {
    let env = env();
    let result: String = env
        .eval(&format!(
            r#"
            {}
            A_Admin.ClearBags()
            add_reagents(1)
            local ok = C_TradeSkillUI.CraftRecipe(RECIPE, 1)
            if ok ~= true then return "craft_failed" end

            local left = reagents_left()
            if left ~= 0 then return "reagents=" .. tostring(left) end
            local out = count_item(OUTPUT)
            if out < 1 then return "output=" .. tostring(out) end
            return "ok"
            "#,
            crafted_recipe_lua()
        ))
        .unwrap();
    assert_eq!(
        result, "ok",
        "CraftRecipe should consume reagents and add output: {result}"
    );
}

#[cfg(trade_skill_ui_api)]
#[test]
fn craft_recipe_respects_modeled_bag_capacity_without_invalid_overflow_slots() {
    use wow_ui_sim::c_api::bag_info::BagInfo;

    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        for bag in 0..=4 {
            sim.bag_info.insert(
                bag,
                BagInfo {
                    num_slots: 0,
                    family: 0,
                    name: Some("Bag".to_string()),
                    inventory_slot: Some(20 + bag),
                    item_id: None,
                    hyperlink: None,
                    owned_identity: None,
                },
            );
        }
    }
    let result: String = env
        .eval(&format!(
            r#"
        {}
        A_Admin.ClearBags()
        add_reagents(1)
        return tostring(C_TradeSkillUI.CraftRecipe(RECIPE, 1)) .. ":" .. REAGENTS[1][2]
        "#,
            crafted_recipe_lua()
        ))
        .unwrap();
    let sim = env.state().borrow();
    let left = sim.bag_items[&(0, 1)].stack_count;
    assert_eq!(result, format!("false:{left}"));
    assert!(!sim.bag_items.keys().any(|(_, slot)| *slot < 1));
}

#[cfg(trade_skill_ui_api)]
#[test]
fn craft_recipe_starts_player_cast_with_output_item_name_for_cast_bar() {
    let env = env();
    let (recipe, ..) = CRAFTED_RECIPE;
    env.exec(&format!(
        r#"
        A_Admin.SetSelectedProfession(164)
        A_Admin.LearnRecipe({recipe})
        A_Admin.SeedReagentsForRecipe({recipe}, 1)
        CRAFTED_RECIPE = {recipe}
        "#,
    ))
    .unwrap();

    let before: bool = env.eval("return UnitCastingInfo('player') ~= nil").unwrap();
    assert!(!before, "player should not already be casting");

    let result: String = env
        .eval(&format!(
            r#"
            {PLAYER_CAST_LUA}
            local events = {{}}
            local listener = CreateFrame("Frame")
            listener:RegisterEvent("UNIT_SPELLCAST_START")
            listener:SetScript("OnEvent", function(_, event, unit)
                table.insert(events, event .. ":" .. tostring(unit))
            end)

            C_TradeSkillUI.CraftRecipe(CRAFTED_RECIPE, 1)
            local name, startTime, endTime, spellID, isTradeSkill = playerCast()
            if not name then return "not_casting" end
            if isTradeSkill ~= true then return "isTradeSkill=" .. tostring(isTradeSkill) end
            if events[1] ~= "UNIT_SPELLCAST_START:player" then
                return "event=" .. tostring(events[1])
            end
            if endTime <= startTime then return "bad_times" end
            return name .. ":" .. tostring(spellID)
            "#
        ))
        .unwrap();

    let (recipe, _, name, _) = CRAFTED_RECIPE;
    let spell_id = if cfg!(feature = "client-wrath") {
        "nil".to_string()
    } else {
        recipe.to_string()
    };
    assert_eq!(result, format!("{name}:{spell_id}"));
}

#[cfg(trade_skill_ui_api)]
#[test]
fn craft_recipe_uses_profession_cast_duration() {
    let env = env();
    let (recipe, ..) = CRAFTED_RECIPE;
    env.exec(&format!(
        r#"
        A_Admin.SetSelectedProfession(164)
        A_Admin.LearnRecipe({recipe})
        A_Admin.SeedReagentsForRecipe({recipe}, 1)
        CRAFTED_RECIPE = {recipe}
        "#,
    ))
    .unwrap();

    let duration_ms: f64 = env
        .eval(&format!(
            r#"
            {PLAYER_CAST_LUA}
            C_TradeSkillUI.CraftRecipe(CRAFTED_RECIPE, 1)
            local _, startTime, endTime = playerCast()
            return endTime - startTime
            "#
        ))
        .unwrap();

    assert!(
        (duration_ms - 2000.0).abs() < 10.0,
        "profession craft cast duration should be ~2000ms, got {duration_ms}"
    );
}

#[cfg(trade_skill_ui_api)]
#[test]
fn craft_recipe_fires_bag_update_events() {
    let env = env();
    let result: String = env
        .eval(
            &(crafted_recipe_lua()
                + r#"
            A_Admin.ClearBags()
            add_reagents(1)

            local listener = CreateFrame("Frame")
            listener:RegisterEvent("BAG_UPDATE")
            listener:RegisterEvent("BAG_UPDATE_DELAYED")
            local bag_update_count = 0
            local bag_delayed_count = 0
            listener:SetScript("OnEvent", function(_, event, bagID)
                if event == "BAG_UPDATE" then
                    bag_update_count = bag_update_count + 1
                elseif event == "BAG_UPDATE_DELAYED" then
                    bag_delayed_count = bag_delayed_count + 1
                end
            end)

            if not C_TradeSkillUI.CraftRecipe(RECIPE, 1) then return "craft_failed" end
            if bag_update_count < 1 then return "bag_update=" .. bag_update_count end
            if bag_delayed_count ~= 1 then return "bag_delayed=" .. bag_delayed_count end
            return "ok"
            "#),
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "CraftRecipe should fire BAG_UPDATE and BAG_UPDATE_DELAYED so the bag UI refreshes: {result}"
    );
}

#[cfg(trade_skill_ui_api)]
#[test]
fn get_remaining_recasts_returns_zero_for_normal_recipes() {
    // The Blizzard ProfessionsCrafting.lua ValidateControls path does
    // `C_TradeSkillUI.GetRemainingRecasts() + 1`, so a missing stub crashes the
    // entire post-craft validation, leaving the Create button greyed and the
    // UI desynced from bag state.
    let env = env();
    let result: f64 = env
        .eval("return C_TradeSkillUI.GetRemainingRecasts()")
        .unwrap();
    assert_eq!(result, 0.0);
}

#[cfg(trade_skill_ui_api)]
#[test]
fn craft_recipe_with_count_consumes_proportionally() {
    let env = env();
    let result: String = env
        .eval(&format!(
            r#"
            {}
            A_Admin.ClearBags()
            add_reagents(3)
            local ok = C_TradeSkillUI.CraftRecipe(RECIPE, 3)
            if ok ~= true then return "craft_failed" end

            local left = reagents_left()
            if left ~= 0 then return "reagents=" .. tostring(left) end
            local out = count_item(OUTPUT)
            if out ~= 3 then return "output=" .. tostring(out) end
            return "ok"
            "#,
            crafted_recipe_lua()
        ))
        .unwrap();
    assert_eq!(
        result, "ok",
        "CraftRecipe(id, 3) should produce 3 outputs and zero reagents: {result}"
    );
}

/// Silver Skeleton Key (19666) makes two items for one craft.
#[cfg(all(trade_skill_ui_api, not(feature = "retail-12-1-5")))]
#[test]
fn craft_recipe_adds_the_output_quantity_of_the_recipe() {
    let env = env();
    let (crafted, keys): (bool, i32) = env
        .eval(&format!(
            r#"
            {COUNT_ITEM}
            A_Admin.ClearBags()
            A_Admin.SeedReagentsForRecipe(19666, 3)
            return C_TradeSkillUI.CraftRecipe(19666, 3), count_item(15869)
            "#
        ))
        .unwrap();
    assert!(crafted);
    assert_eq!(keys, 6);
}

#[cfg(trade_skill_ui_api)]
#[test]
fn craft_recipe_returns_false_and_no_op_when_reagents_missing() {
    let env = env();
    let result: String = env
        .eval(&format!(
            r#"
            {}
            A_Admin.ClearBags()
            local ok = C_TradeSkillUI.CraftRecipe(RECIPE, 1)
            if ok ~= false then return "expected_false got=" .. tostring(ok) end
            -- bags should still be empty
            local left = reagents_left()
            local out = count_item(OUTPUT)
            if left ~= 0 or out ~= 0 then
                return "bags_changed reagents=" .. left .. " out=" .. out
            end
            return "ok"
            "#,
            crafted_recipe_lua()
        ))
        .unwrap();
    assert_eq!(
        result, "ok",
        "CraftRecipe with missing reagents should be a no-op: {result}"
    );
}

#[test]
fn set_reagent_count_creates_then_replaces_then_clears() {
    let env = env();
    let result: String = env
        .eval(&format!(
            r#"
            {COUNT_ITEM}
            A_Admin.ClearBags()

            -- Create a fresh slot.
            A_Admin.SetReagentCount(210934, 5)
            local first = count_item(210934)
            if first ~= 5 then return "create=" .. first end

            -- Replace, not append, when the item is already present.
            A_Admin.SetReagentCount(210934, 12)
            local replaced = count_item(210934)
            if replaced ~= 12 then return "replace=" .. replaced end

            -- qty=0 clears every slot for that item.
            A_Admin.SetReagentCount(210934, 0)
            local cleared = count_item(210934)
            if cleared ~= 0 then return "clear=" .. cleared end

            return "ok"
            "#
        ))
        .unwrap();
    assert_eq!(
        result, "ok",
        "SetReagentCount should create / replace / clear: {result}"
    );
}

#[test]
fn set_reagent_count_collapses_duplicate_slots_into_one() {
    let env = env();
    let result: String = env
        .eval(&format!(
            r#"
            {COUNT_ITEM}
            A_Admin.ClearBags()
            -- Manually plant two stacks of the same item across two slots,
            -- then SetReagentCount should collapse them into a single
            -- slot with the requested total (not 2 stacks adding up).
            A_Admin.AddBagItem(0, 1, 210934, 4)
            A_Admin.AddBagItem(0, 2, 210934, 7)
            local before = count_item(210934)
            if before ~= 11 then return "before=" .. before end

            A_Admin.SetReagentCount(210934, 20)
            local after = count_item(210934)
            if after ~= 20 then return "after=" .. after end

            -- Confirm only one slot now holds the item.
            local slot_count = 0
            for slot = 1, C_Container.GetContainerNumSlots(0) do
                local info = C_Container.GetContainerItemInfo(0, slot)
                if info and info.itemID == 210934 then
                    slot_count = slot_count + 1
                end
            end
            if slot_count ~= 1 then return "slots=" .. slot_count end

            return "ok"
            "#
        ))
        .unwrap();
    assert_eq!(
        result, "ok",
        "SetReagentCount should collapse duplicate slots into one: {result}"
    );
}

#[cfg(trade_skill_ui_api)]
#[test]
fn seed_reagents_for_recipe_makes_it_craftable_at_count_one() {
    let env = env();
    let result: String = env
        .eval(&format!(
            r#"
            {}
            A_Admin.ClearBags()
            local ok = A_Admin.SeedReagentsForRecipe(RECIPE, 1)
            if ok ~= true then return "seed_failed" end
            if C_TradeSkillUI.GetCraftableCount(RECIPE) ~= 1 then
                return "not_craftable"
            end
            for index, reagent in ipairs(REAGENTS) do
                local count = count_item(reagent[1])
                if count ~= reagent[2] then return "r" .. index .. "=" .. count end
            end
            return "ok"
            "#,
            crafted_recipe_lua()
        ))
        .unwrap();
    assert_eq!(
        result, "ok",
        "SeedReagentsForRecipe(id, 1) should populate exactly one craft worth: {result}"
    );
}

#[cfg(trade_skill_ui_api)]
#[test]
fn seed_reagents_for_recipe_supports_count_arg() {
    let env = env();
    let result: String = env
        .eval(&format!(
            r#"
            {}
            A_Admin.ClearBags()
            A_Admin.SeedReagentsForRecipe(RECIPE, 4)
            for index, reagent in ipairs(REAGENTS) do
                local count = count_item(reagent[1])
                if count ~= 4 * reagent[2] then return "r" .. index .. "=" .. count end
            end
            -- And the recipe is craftable 4 times but not 5.
            if C_TradeSkillUI.GetCraftableCount(RECIPE) ~= 4 then return "not_4" end
            return "ok"
            "#,
            crafted_recipe_lua()
        ))
        .unwrap();
    assert_eq!(
        result, "ok",
        "SeedReagentsForRecipe should scale by count: {result}"
    );
}

#[cfg(trade_skill_ui_api)]
#[test]
fn get_dependent_reagents_returns_empty_table_for_unknown_reagent() {
    // Regression: GetDependentReagents used to be unregistered, so callers
    // got nil and `ipairs(nil)` crashed in
    // ProfessionsRecipeTransactionMixin:AreDependentReagentsAllocated.
    let env = env();
    let result: String = env
        .eval(
            r#"
            local r = C_TradeSkillUI.GetDependentReagents({ itemID = 210934 })
            if type(r) ~= "table" then return "type=" .. type(r) end
            -- Iterating with ipairs must not error; current data has no deps.
            local count = 0
            for _ in ipairs(r) do count = count + 1 end
            return "count=" .. count
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "count=0",
        "GetDependentReagents must return an empty table (not nil) for reagents with no declared deps: {result}"
    );
}

#[cfg(trade_skill_ui_api)]
#[test]
fn get_dependent_reagents_handles_nil_or_malformed_input() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local cases = {
                C_TradeSkillUI.GetDependentReagents(nil),
                C_TradeSkillUI.GetDependentReagents({}),
                C_TradeSkillUI.GetDependentReagents({ currencyID = 3008 }),
            }
            for i, r in ipairs(cases) do
                if type(r) ~= "table" then return "case " .. i .. " type=" .. type(r) end
                for _ in ipairs(r) do return "case " .. i .. " unexpected entries" end
            end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "{result}");
}

#[test]
fn seed_reagents_for_unknown_recipe_returns_false() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.ClearBags()
            return tostring(A_Admin.SeedReagentsForRecipe(99999, 1))
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "false",
        "SeedReagentsForRecipe with unknown id should return false"
    );
}

#[cfg(trade_skill_ui_api)]
#[test]
fn abandon_skill_removes_profession_from_get_professions() {
    let env = env_with_abandon();
    let result: String = env
        .eval(
            r#"
            -- Before: both primaries present.
            local p1, p2 = GetProfessions()
            if p1 == nil or p2 == nil then return "before_missing p1=" .. tostring(p1) .. " p2=" .. tostring(p2) end

            -- Abandon Blacksmithing (skill_line_id 164, PROFESSIONS index 1).
            AbandonProfession(164)

            local a1, a2 = GetProfessions()
            -- Mining survives at slot 1 (index 2 in PROFESSIONS array).
            if a1 ~= 2 then return "slot1=" .. tostring(a1) end
            if a2 ~= nil then return "slot2_not_nil=" .. tostring(a2) end

            -- GetProfessionInfo for the abandoned index returns nil.
            local info = GetProfessionInfo(1)
            if info ~= nil then return "info_not_nil=" .. tostring(info) end

            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "AbandonSkill(164) should remove Blacksmithing from all profession queries: {result}"
    );
}

#[test]
fn relearn_profession_round_trip() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.UnlearnProfession(164)
            local a1, a2 = GetProfessions()
            if a1 ~= 2 then return "after_unlearn slot1=" .. tostring(a1) end
            if a2 ~= nil then return "after_unlearn slot2=" .. tostring(a2) end

            A_Admin.RelearnProfession(164)
            local b1, b2 = GetProfessions()
            if b1 == nil or b2 == nil then return "after_relearn missing b1=" .. tostring(b1) .. " b2=" .. tostring(b2) end

            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "UnlearnProfession/RelearnProfession round trip: {result}"
    );
}

/// `C_SkillInfo` reads the profession state; the stock paper doll and the unlearn
/// dialog of PTR call it.
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
#[test]
fn abandon_skill_removes_the_skill_line() {
    env()
        .exec(
            r#"
            local count = C_SkillInfo.GetNumSkillLines()
            local info = C_SkillInfo.GetSkillLineInfoByID(164)
            assert(info.skillID == 164 and info.isAbandonable and not info.isHeader)
            assert(info.rank > 0 and info.maxRank >= info.rank)
            C_SkillInfo.AbandonSkill(164)
            assert(C_SkillInfo.GetSkillLineInfoByID(164) == nil)
            assert(C_SkillInfo.GetNumSkillLines() == count - 1)
            "#,
        )
        .unwrap();
}

#[cfg(trade_skill_ui_api)]
#[test]
fn abandon_skill_clears_selection_when_selected_unlearned() {
    let env = env_with_abandon();
    let result: String = env
        .eval(
            r#"
            A_Admin.SetSelectedProfession(164)
            AbandonProfession(164)

            -- GetChildProfessionInfo should not return Blacksmithing.
            local info = C_TradeSkillUI.GetChildProfessionInfo()
            if info ~= nil and info.skillLineID == 164 then
                return "still_selected skill_line=" .. tostring(info.skillLineID)
            end

            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "AbandonSkill should clear selection when the abandoned profession was selected: {result}"
    );
}

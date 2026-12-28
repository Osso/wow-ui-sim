//! Mists `GameTooltip:SetEquipmentSet` and `SetAchievementByID` through their
//! stock hovers. See `docs/specs/classic-tooltip-setters.md`.
#![cfg(feature = "client-mists")]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use std::collections::HashMap;
use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_UIPanels_Game"]);
    env.state().borrow_mut().lua_errors.clear();
    env
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).expect("tooltip script");
    env.fire_on_update(0.1).expect("next frame");
}

fn assert_no_lua_errors(env: &WowLuaEnv) {
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "{errors:?}");
}

/// Opens the equipment manager with one saved set and hooks the script.
const SAVED_SET: &str = r#"
    A_Admin.EquipItem(1, 12640)
    -- The ranged slot (18) is not part of the summary.
    Worn = 0
    for slot = 1, 19 do
        if slot ~= 18 and GetInventoryItemID("player", slot) then Worn = Worn + 1 end
    end
    C_EquipmentSet.CreateEquipmentSet("Tank", 132089)
    SetID = C_EquipmentSet.GetEquipmentSetID("Tank")
    Fired = 0
    GameTooltip:HookScript("OnTooltipSetEquipmentSet", function(self)
        assert(self:NumLines() > 1, "the script runs after the lines")
        Fired = Fired + 1
    end)
    ToggleCharacter("PaperDollFrame")
    PaperDollFrame_SetSidebar(PaperDollFrame, 3)
    PaperDollEquipmentManagerPane_Update(true)
"#;

#[test]
fn hovering_a_saved_set_row_shows_its_summary() {
    let env = env();
    run(&env, SAVED_SET);
    run(
        &env,
        r#"
        local row
        PaperDollFrame.EquipmentManagerPane.ScrollBox:ForEachFrame(function(button)
            if button.setID == SetID then row = button end
        end)
        assert(row, "set row")
        row:GetScript("OnEnter")(row)
        assert(GameTooltip:IsShown())
        assert(GameTooltipTextLeft1:GetText() == "Tank", tostring(GameTooltipTextLeft1:GetText()))
        assert(GameTooltipTextRight1:GetText() == format(ITEMS_VARIABLE_QUANTITY, Worn):gsub('|4(.-):(.-);', Worn == 1 and '%1' or '%2'))
        assert(GameTooltipTextLeft2:GetText() == format(ITEMS_EQUIPPED, Worn):gsub('|4(.-):(.-);', Worn == 1 and '%1' or '%2'))
        assert(Fired == 1, Fired)
        assert(C_TooltipInfo == nil or C_TooltipInfo.GetEquipmentSet == nil, "no such getter")
        "#,
    );
    assert_no_lua_errors(&env);
}

#[test]
fn a_set_is_found_by_id_numeric_string_and_name() {
    let env = env();
    run(&env, SAVED_SET);
    run(
        &env,
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        for _, argument in ipairs({ SetID, tostring(SetID), "Tank" }) do
            GameTooltip:ClearLines()
            GameTooltip:SetEquipmentSet(argument)
            assert(GameTooltipTextLeft1:GetText() == "Tank", tostring(argument))
        end
        -- An unknown set keeps the old content and runs no script.
        local lines, fired = GameTooltip:NumLines(), Fired
        GameTooltip:SetEquipmentSet(999)
        GameTooltip:SetEquipmentSet("tank")
        assert(GameTooltip:NumLines() == lines and Fired == fired)
        assert(not pcall(GameTooltip.SetEquipmentSet, GameTooltip, {}))
        "#,
    );
    assert_no_lua_errors(&env);
}

/// The saved head item is taken off and destroyed, so its slot is missing.
#[test]
fn a_saved_item_that_is_gone_is_a_missing_slot() {
    let env = env();
    run(&env, SAVED_SET);
    env.state().borrow_mut().player.equipped_items.remove(&1);
    run(
        &env,
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetEquipmentSet(SetID)
        assert(GameTooltipTextRight1:GetText() == format(ITEMS_VARIABLE_QUANTITY, Worn):gsub('|4(.-):(.-);', Worn == 1 and '%1' or '%2'))
        local last = _G["GameTooltipTextLeft" .. GameTooltip:NumLines()]:GetText()
        assert(last == format(ITEM_MISSING, HEADSLOT), tostring(last))
        "#,
    );
    assert_no_lua_errors(&env);
}

/// Both weapon slots save one item ID and one such item is worn. The main hand takes it
/// (INFERRED order). Each round builds a new map, so a map order cannot pass by chance.
#[test]
fn one_owned_item_fills_the_first_of_two_slots_that_save_it() {
    let env = env();
    run(&env, SAVED_SET);
    for _ in 0..16 {
        let saved = HashMap::from([(16, 12640), (17, 12640)]);
        env.state().borrow_mut().equipment_manager.sets[0].item_ids = saved;
        run(
            &env,
            r#"
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            GameTooltip:SetEquipmentSet(SetID)
            assert(GameTooltipTextRight1:GetText() == format(ITEMS_VARIABLE_QUANTITY, 2))
            local last = _G["GameTooltipTextLeft" .. GameTooltip:NumLines()]:GetText()
            assert(last == format(ITEM_MISSING, SECONDARYHANDSLOT), tostring(last))
            "#,
        );
    }
    assert_no_lua_errors(&env);
}

/// Runs the stock hover of a pet slot requirement. The Mists loadout producer
/// never locks a slot, so this stamps the field as `Blizzard_PetCollection.lua:568`
/// does, with a string ID of a modeled achievement.
const PET_REQUIREMENT_HOVER: &str = r#"
    local fired = 0
    GameTooltip:HookScript("OnTooltipSetAchievement", function(self)
        assert(self:NumLines() > 1, "the script runs after the lines")
        fired = fired + 1
    end)
    local requirement = PetJournal.Loadout.Pet2.requirement
    requirement.achievementID = "6"
    requirement:GetScript("OnEnter")(requirement)

    local _, name, _, completed, _, _, _, description = GetAchievementInfo(6)
    assert(not completed)
    assert(GameTooltip:IsShown() and GameTooltip:NumLines() == 5, GameTooltip:NumLines())
    assert(GameTooltipTextLeft1:GetText() == name)
    assert(GameTooltipTextLeft3:GetText()
        == format(ACHIEVEMENT_TOOLTIP_IN_PROGRESS, UnitName("player")))
    assert(GameTooltipTextLeft5:GetText() == description)
    assert(fired == 1, fired)

    local shown, message = pcall(GameTooltip.SetAchievementByID, GameTooltip, "999999")
    assert(not shown and message:find("Achievement ID 999999 not found", 1, true), message)
    GameTooltip:SetAchievementByID("none")
    GameTooltip:SetAchievementByID()
    assert(GameTooltip:NumLines() == 5 and fired == 1)
"#;

#[test]
fn hovering_a_pet_slot_requirement_shows_the_achievement() {
    let env = env();
    run(&env, "ToggleCollectionsJournal(2)");
    env.state().borrow_mut().lua_errors.clear();
    run(&env, PET_REQUIREMENT_HOVER);
    assert_no_lua_errors(&env);
}

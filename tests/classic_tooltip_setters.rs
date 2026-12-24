//! Mists `GameTooltip:SetEquipmentSet` and `SetAchievementByID` through their
//! stock hovers. See `docs/specs/classic-tooltip-setters.md`.
#![cfg(feature = "client-mists")]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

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
    Worn = 0
    for slot = 1, 19 do
        if GetInventoryItemID("player", slot) then Worn = Worn + 1 end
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
        assert(GameTooltipTextRight1:GetText() == format(ITEMS_VARIABLE_QUANTITY, Worn))
        assert(GameTooltipTextLeft2:GetText() == format(ITEMS_EQUIPPED, Worn))
        assert(Fired == 1, Fired)
        "#,
    );
    assert_no_lua_errors(&env);
}

#[test]
fn an_unknown_set_shows_nothing() {
    let env = env();
    run(
        &env,
        r#"
        local fired = 0
        GameTooltip:HookScript("OnTooltipSetEquipmentSet", function() fired = fired + 1 end)
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetEquipmentSet(999)
        assert(GameTooltip:NumLines() == 0 and fired == 0)
        "#,
    );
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

    GameTooltip:SetAchievementByID("999999")
    assert(GameTooltip:NumLines() == 0 and fired == 1)
"#;

#[test]
fn hovering_a_pet_slot_requirement_shows_the_achievement() {
    let env = env();
    run(&env, "ToggleCollectionsJournal(2)");
    env.state().borrow_mut().lua_errors.clear();
    run(&env, PET_REQUIREMENT_HOVER);
    assert_no_lua_errors(&env);
}

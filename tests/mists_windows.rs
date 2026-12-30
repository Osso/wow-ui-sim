//! Buttons of the original Mists windows that call functions of the Classic clients only.
#![cfg(feature = "client-mists")]

use crate::common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors};
use wow_ui_sim::lua_api::WowLuaEnv;

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

const HUNTER: i32 = 3;

fn mists_env() -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &[]);
    clear_recorded_lua_errors(&env);
    env
}

fn run(env: &WowLuaEnv, script: &str) {
    env.exec(script).unwrap();
    env.process_timers().unwrap();
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

fn hunter_env() -> WowLuaEnv {
    let env = mists_env();
    env.state().borrow_mut().player.class_index = HUNTER;
    env
}

const OPEN_PET_TAB: &str = "
    ToggleTalentFrame()
    PlayerTalentFrameTab4:Click()
    PetTab = PlayerTalentFramePetSpecialization
    assert(PetTab:IsVisible())
";

#[test]
fn the_pet_tab_lists_the_three_pet_specializations() {
    let env = hunter_env();
    run(&env, OPEN_PET_TAB);
    run(
        &env,
        r#"
        local expected = {
            { 'Ferocity', DAMAGER, 'Rabid' },
            { 'Tenacity', TANK, 'Last Stand' },
            { 'Cunning', DAMAGER, 'Roar of Sacrifice' },
        }
        for index, row in ipairs(expected) do
            local button = PetTab['specButton' .. index]
            assert(button.specName:GetText() == row[1], button.specName:GetText())
            assert(button.roleName:GetText() == row[2], button.roleName:GetText())
            button:Click()
            local ability = PetTab.spellsScroll.child.abilityButton1
            assert(ability.name:GetText() == row[3], tostring(ability.name:GetText()))
        end
        assert(not PetTab.specButton4:IsShown())
        assert(not PetTab.learnButton:IsEnabled(), 'no pet, nothing to learn')
        "#,
    );
}

#[test]
fn a_summoned_pet_learns_a_specialization() {
    let env = hunter_env();
    run(
        &env,
        "A_Admin.SetPet({ icon = 'icon', name = 'Wolf', level = 90, healthMax = 100 })",
    );
    run(&env, OPEN_PET_TAB);
    run(
        &env,
        r#"
        assert(IsPetActive())
        assert(C_SpecializationInfo.GetSpecialization(nil, true, 1) == nil)
        PlayerSpec = C_SpecializationInfo.GetSpecialization()
        PetTab.specButton2:Click()
        PetTab.learnButton:Click()
        assert(StaticPopup1.which == 'CONFIRM_LEARN_SPEC')
        StaticPopup1Button1:Click()
        "#,
    );
    run(
        &env,
        r#"
        assert(C_SpecializationInfo.GetSpecialization(nil, true, 1) == 2)
        assert(PetTab.specButton2.learnedTex:IsShown(), 'the window marks the choice')
        assert(not PetTab.learnButton:IsEnabled())
        assert(C_SpecializationInfo.GetSpecialization() == PlayerSpec, 'the player keeps the choice')
        "#,
    );
    run(
        &env,
        r#"
        A_Admin.SetPet({ icon = 'icon', name = 'Bear', level = 90, healthMax = 100 })
        assert(C_SpecializationInfo.GetSpecialization(nil, true, 1) == nil, 'a new pet has no choice')
        "#,
    );
}

#[test]
fn a_dragged_pet_ability_is_on_the_cursor() {
    let env = hunter_env();
    run(
        &env,
        "A_Admin.SetPet({ icon = 'icon', name = 'Wolf', level = 90, healthMax = 100 })",
    );
    run(&env, OPEN_PET_TAB);
    run(
        &env,
        r#"
        local ability = PetTab.spellsScroll.child.abilityButton1
        assert(not ability.disabled)
        ability:GetScript('OnDragStart')(ability)
        local kind, _, _, spellID = GetCursorInfo()
        assert(kind == 'spell' and spellID == ability.spellID, tostring(kind) .. tostring(spellID))
        "#,
    );
}

#[test]
fn the_challenges_tab_opens_at_the_maximum_level() {
    let env = mists_env();
    run(
        &env,
        r#"
        A_Admin.SetPlayerLevel(89)
        PVEFrame_ToggleFrame('GroupFinderFrame')
        assert(not PVEFrameTab3:IsShown(), 'below the maximum level')
        PVEFrame_ToggleFrame()
        A_Admin.SetPlayerLevel(90)
        PVEFrame_ToggleFrame('GroupFinderFrame')
        PVEFrameTab3:Click()
        assert(ChallengesFrame:IsVisible())
        ChallengesFrameDungeonButton9:Click()
        "#,
    );
    run(
        &env,
        r#"
        assert(ChallengesFrame.details.MapName:GetText() == ChallengesFrameDungeonButton9.text:GetText())
        assert(ChallengesFrame.details.RecordTime:GetText() == CHALLENGES_NO_TIME)
        "#,
    );
}

#[test]
fn the_banner_of_a_new_level_lists_the_new_spells() {
    const PALADIN: i32 = 2;
    let env = mists_env();
    env.state().borrow_mut().player.class_index = PALADIN;
    run(
        &env,
        r#"
        A_Admin.FireEvent('PLAYER_LEVEL_UP', 72, 0, 0, 0, 0, 0, 0, 0, 0)
        assert(LevelUpDisplay:IsShown())
        local spells = {}
        for _, unlock in ipairs(LevelUpDisplay.unlockList) do
            if unlock.entryType == 'spell' then
                table.insert(spells, unlock.text)
            end
        end
        assert(#spells == 1 and spells[1] == 'Avenging Wrath', table.concat(spells, ', '))
        assert(select('#', GetCurrentLevelSpells(73)) == 0)
        "#,
    );
}

#[test]
fn a_pandaren_joins_a_faction_once() {
    let env = mists_env();
    run(
        &env,
        r#"
        local PANDAREN = 12
        A_Admin.SetPlayerRace(PANDAREN)
        assert(UnitFactionGroup('player') == 'Neutral')
        Results = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('NEUTRAL_FACTION_SELECT_RESULT')
        listener:SetScript('OnEvent', function(_, _, success) table.insert(Results, success) end)
        A_Admin.FireEvent('SHOW_FACTION_SELECT_UI')
        assert(DestinyFrame:IsShown())
        DestinyHordeButton:Click()
        assert(not DestinyFrame:IsShown())
        "#,
    );
    run(
        &env,
        r#"
        assert(#Results == 1 and Results[1] == true)
        assert(UnitFactionGroup('player') == 'Horde')
        NeutralPlayerSelectFaction(2)
        "#,
    );
    run(
        &env,
        r#"
        assert(#Results == 2 and Results[2] == false, 'the choice is final')
        assert(UnitFactionGroup('player') == 'Horde')
        "#,
    );
}

#[test]
fn the_eclipse_bar_of_a_balance_druid_follows_the_energy() {
    const DRUID: i32 = 11;
    let env = mists_env();
    env.state().borrow_mut().player.class_index = DRUID;
    run(
        &env,
        r#"
        C_SpecializationInfo.SetSpecialization(1)
        EclipseBarFrame:UpdateShown()
        assert(EclipseBarFrame:IsShown())
        assert(UnitPowerMax('player', Enum.PowerType.Balance) == 100)
        A_Admin.SetPlayerPower(-50, 100, Enum.PowerType.Balance)
        EclipseBarFrame:Update()
        local _, _, _, x = EclipseBarFrame.marker:GetPoint(1)
        assert(math.abs(x + ECLIPSE_BAR_TRAVEL / 2) < 0.01, x)

        assert(GetEclipseDirection() == 'none')
        A_Admin.SetEclipseDirection('sun')
        assert(GetEclipseDirection() == 'sun')
        local _, top = EclipseBarFrame.marker:GetTexCoord()
        assert(math.abs(top - ECLIPSE_MARKER_COORDS.sun[3]) < 0.001, top)
        assert(not pcall(A_Admin.SetEclipseDirection, 'east'))
        "#,
    );
}

#[test]
fn class_resources_are_not_the_mana_of_the_player() {
    run(
        &mists_env(),
        r#"
        local maxima = { BurningEmbers = 40, DemonicFury = 1000, ShadowOrbs = 3 }
        for name, maximum in pairs(maxima) do
            local power = Enum.PowerType[name]
            assert(UnitPower('player', power) == 0, name)
            assert(UnitPowerMax('player', power) == maximum, name)
        end
        "#,
    );
}

#[test]
fn a_glyph_is_replaced_and_removed_through_its_popups() {
    let env = mists_env();
    run(
        &env,
        r#"
        GLYPH = 5001
        ToggleTalentFrame()
        PlayerTalentFrame_ShowGlyphFrame()
        assert(GlyphFrame:IsVisible())
        Events = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('GLYPH_ADDED')
        listener:RegisterEvent('GLYPH_REMOVED')
        listener:SetScript('OnEvent', function(_, event, id) table.insert(Events, event .. id) end)

        C_GlyphInfo.UseGlyph(GLYPH)
        GlyphFrameGlyph1:Click('LeftButton')
        assert(select(6, GetGlyphSocketInfo(1)) == GLYPH)

        C_GlyphInfo.UseGlyph(GLYPH)
        GlyphFrameGlyph1:Click('LeftButton')
        assert(StaticPopup_Visible('CONFIRM_GLYPH_PLACEMENT'))
        StaticPopup1Button1:Click()
        assert(not HasPendingGlyphCast())
        "#,
    );
    run(
        &env,
        r#"
        A_Admin.SetShiftKeyDown(true)
        GlyphFrameGlyph1:Click('RightButton')
        A_Admin.SetShiftKeyDown(false)
        assert(StaticPopup_Visible('CONFIRM_REMOVE_GLYPH'))
        StaticPopup1Button1:Click()
        assert(select(6, GetGlyphSocketInfo(1)) == nil)
        assert(table.concat(Events, ' ') == 'GLYPH_ADDED1 GLYPH_ADDED1 GLYPH_REMOVED1', table.concat(Events, ' '))
        "#,
    );
}

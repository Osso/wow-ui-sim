#![cfg(feature = "client-retail")]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use crate::common::blizzard_addon_harness::{blizzard_ui_dir, load_blizzard_addon_closure_into_env};
use wow_ui_sim::lua_api::WowLuaEnv;

fn load_panel(addon: &str) -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &[]);
    let loaded = load_blizzard_addon_closure_into_env(&env, &blizzard_ui_dir(), &[addon], &[]);
    assert!(loaded.iter().any(|name| name == addon), "{addon} must be selected");
    env
}

#[test]
fn original_war_mode_button_enforces_eligibility_and_changes_desire() {
    let env = load_panel("Blizzard_PlayerSpells");
    env.exec(WAR_MODE).unwrap();
}

const WAR_MODE: &str = r#"
    A_Admin.SetPlayerLevel(10)
    A_Admin.SetPvpProgressState('{"warModeEnabled":true}')
    PlayerSpellsUtil.ToggleClassTalentFrame()
    local button = PlayerSpellsFrame.TalentsFrame.WarmodeButton
    assert(button:IsVisible())
    local function hover()
        button:GetScript('OnEnter')(button)
        assert(GameTooltip:IsShown())
    end
    local function hasLine(expected)
        for i=1,GameTooltip:NumLines() do
            local line = _G['GameTooltipTextLeft'..i]
            if line and line:GetText() == expected then return true end
        end
        return false
    end
    hover()
    assert(hasLine(PVP_TALENT_SLOT_LOCKED:format(C_PvP.GetPvpTalentsUnlockedLevel())))
    A_Admin.SetPlayerLevel(80)
    A_Admin.SetWarModeObservation(false, false, false)
    hover()
    assert(not hasLine(PVP_TALENT_SLOT_LOCKED:format(C_PvP.GetPvpTalentsUnlockedLevel())))
    local locationLine = UnitFactionGroup('player') == PLAYER_FACTION_GROUP[0] and PVP_WAR_MODE_NOT_NOW_HORDE or PVP_WAR_MODE_NOT_NOW_ALLIANCE
    assert(hasLine(locationLine))
    button:Click()
    assert(not C_PvP.IsWarModeDesired())
    A_Admin.SetWarModeObservation(true, false, false)
    hover()
    assert(not hasLine(locationLine))
    A_Admin.SetInCombat(true)
    hover()
    assert(hasLine(SPELL_FAILED_AFFECTING_COMBAT) and not hasLine(locationLine))
    button:Click()
    assert(not C_PvP.IsWarModeDesired())
    A_Admin.SetInCombat(false)
    button:Click()
    assert(C_PvP.IsWarModeDesired())
    assert(button.Swords:GetAtlas() == 'pvptalents-warmode-swords')
    button:Click()
    assert(not C_PvP.IsWarModeDesired())
    assert(button.Swords:GetAtlas() == 'pvptalents-warmode-swords-disabled')
    A_Admin.SetWarModeObservation(false, true, false)
    hover()
    assert(hasLine(PVP_WAR_MODE_ENABLED))
    A_Admin.SetWarModeObservation(false, false, false)
    hover()
    assert(not hasLine(PVP_WAR_MODE_ENABLED))
"#;

#[test]
fn original_inspect_pvp_tab_displays_independent_rating_records() {
    let env = load_panel("Blizzard_InspectUI");
    env.exec(INSPECT).unwrap();
}

const INSPECT: &str = r#"
    A_Admin.SetPartySize(1)
    A_Admin.SetPartyMember(1, 'Jaina', 8, 80)
    A_Admin.SetPvpTalentUiAvailability(true, '')
    InspectUnit('party1')
    A_Admin.FireEvent('INSPECT_READY', UnitGUID('party1'))
    InspectFrameTab2:Click()
    assert(InspectPVPFrame:IsVisible())
    for _,n in ipairs({1300, 1900}) do
        A_Admin.SetInspectHonorData('party1', 3, n+1, 7, 0, 0)
        A_Admin.SetInspectRatings('party1', ('{"4":{"rating":%d,"played":25,"won":12},"7":{"rating":%d,"played":5,"won":3,"roundsPlayed":30,"roundsWon":18},"9":{"rating":%d,"played":20,"won":14},"1":{"rating":%d,"played":15,"won":9},"2":{"rating":%d,"played":10,"won":4}}'):format(n,n+1,n+2,n+3,n+4))
        A_Admin.FireEvent('INSPECT_HONOR_UPDATE')
        assert(InspectPVPFrame.HKs:GetText() == INSPECT_HONORABLE_KILLS:format(n+1))
        assert(select('#', GetInspectHonorData()) == 7)
        for _,r in ipairs({{4,n},{7,n+1},{9,n+2}}) do
            assert(select('#', GetInspectArenaData(r[1])) == 5)
            assert(GetInspectArenaData(r[1]) == r[2])
        end
        assert(select('#', GetInspectArenaData(0)) == 0 and select('#', GetInspectArenaData(10)) == 0)
        for _,r in ipairs({{'RatedBG',n,12,13},{'RatedSoloShuffle',n+1,18,12},{'RatedBGBlitz',n+2,14,6},{'Arena2v2',n+3,9,6},{'Arena3v3',n+4,4,6}}) do
            local row = InspectPVPFrame[r[1]]
            assert(row:IsVisible() and row.Rating:GetText() == tostring(r[2]))
            assert(row.Record:GetText() == PVP_RECORD_DESCRIPTION:format(r[3],r[4]))
        end
    end
"#;

#[test]
fn original_rated_pvp_tooltips_display_separate_spec_statistics() {
    let env = load_panel("Blizzard_PVPUI");
    env.exec(RATED_STATS).unwrap();
}

const RATED_STATS: &str = r#"
    local initial = ConquestFrame.RatedSoloShuffle
    initial:GetScript('OnEnter')(initial)
    assert(not ConquestTooltip.WeeklyMostPlayedSpec:IsShown())
    initial:GetScript('OnLeave')(initial)
    for _,n in ipairs({5, 13}) do
        A_Admin.SetRatedPvpSpecStats(65, n, 70, n+1, 66, n+2, 70, n+3)
        for _,row in ipairs({{ConquestFrame.RatedSoloShuffle,65,n,70,n+1},{ConquestFrame.RatedBGBlitz,66,n+2,70,n+3}}) do
            local button = row[1]
            button:GetScript('OnEnter')(button)
            assert(ConquestTooltip:IsShown() and ConquestTooltip.WeeklyMostPlayedSpec:IsShown())
            assert(ConquestTooltip.WeeklyMostPlayedSpec:GetText() == PVP_MOST_PLAYED_SPEC:format(PlayerUtil.GetSpecNameBySpecID(row[2]),row[3]))
            assert(ConquestTooltip.SeasonMostPlayedSpec:GetText() == PVP_MOST_PLAYED_SPEC:format(PlayerUtil.GetSpecNameBySpecID(row[4]),row[5]))
            button:GetScript('OnLeave')(button)
        end
    end
"#;

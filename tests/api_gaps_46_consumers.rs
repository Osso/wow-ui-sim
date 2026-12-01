#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{QuestLogEntry, QuestScenario};

#[cfg(feature = "client-retail")]
const ZONES: (i32, i32) = (1, 37);
#[cfg(feature = "client-wowforever")]
const ZONES: (i32, i32) = (1411, 1429);

fn with_map(run: impl FnOnce(&WowLuaEnv)) {
    with_blizzard_addon_startup_shape(
        &["Blizzard_WorldMap", "Blizzard_FrameXML", "Blizzard_UIParentPanelManager"],
        &[],
        |env, loaded| {
            assert!(loaded.iter().any(|name| name == "Blizzard_WorldMap"));
            run(env);
        },
    );
}

fn with_zones(script: &str) -> String {
    format!("local a, b = {}, {}\n{script}", ZONES.0, ZONES.1)
}

fn run_map(script: &str) {
    with_map(|env| env.exec(&with_zones(script)).unwrap());
}

const MAP_HELPERS: &str = r#"
    local function supply(snapshot)
        A_Admin.SetQuestMapSnapshot(snapshot)
    end
    local function open(map)
        if not WorldMapFrame:IsShown() then ToggleWorldMap() end
        WorldMapFrame:SetMapID(map)
    end
    local function pin(template)
        return WorldMapFrame:EnumeratePinsByTemplate(template)()
    end
"#;

fn map_case(body: &str) -> String {
    format!("{MAP_HELPERS}\n{body}")
}

#[test]
fn overlay_switches_between_threat_and_invasion() {
    run_map(&map_case(OVERLAYS));
}

const OVERLAYS: &str = r#"
    local threat = 'WorldMapThreatOverlayPinTemplate'
    local invasion = 'WorldMapInvasionOverlayPinTemplate'
    supply(('{"threatMaps":[%d],"invasions":{"%d":771}}'):format(a, b))
    open(a)
    assert(pin(threat) and not pin(invasion), 'first map displays its threat overlay')
    open(b)
    assert(not pin(threat) and pin(invasion), 'second map displays its invasion overlay')
    open(a)
    assert(pin(threat) and not pin(invasion), 'return to the first map restores its threat overlay')
"#;

#[test]
fn original_race_provider_uses_each_maps_pois() {
    run_map(&map_case(RACES));
}

const RACES: &str = r#"
    supply(([[{"races":{"%d":[{"id":611, "name":"Slalom", "x":0.25, "y":0.4,"atlas":"racing"}],
        "%d":[{"id":612,"name":"Circuit","x":0.65,"y":0.7,"atlas":"racing"}]}}]]):format(a,b))
    SetCVar('dragonRidingRacesFilter', 1)
    for _, case in ipairs({{a, 611, 0.25}, {b, 612, 0.65}}) do
        open(case[1])
        local race = pin('DragonridingRacePinTemplate')
        assert(race and race:GetPoiInfo().areaPoiID == case[2], 'race selection follows the map')
        local x = race:GetPosition()
        assert(math.abs(x - case[3]) < 0.001, 'the original race pin uses the supplied position')
    end
"#;

const QUEST_MAP_ROWS: &str = r#"
    local function questRows(a, b)
        return ([[{"lines":{"71":{"questIDs":[80101]},"72":{"questIDs":[80102]}},"offers":[
            {"mapID":%d,"questID":80101,"questLineID":71,"questName":"First trail","x":0.31,"y":0.41,"accountCompleted":true,"forceVisible":true,"ignoreAccountFilter":true},
            {"mapID":%d,"questID":80102,"questLineID":72,"questName":"Second trail","x":0.62,"y":0.72,"accountCompleted":true,"forceVisible":true}] }]]):format(a, b)
    end
    local function offer()
        return pin('QuestOfferPinTemplate')
    end
    local function expectOffer(id, x)
        local p = offer()
        assert(p and p.questID == id, 'original map shows ' .. id)
        assert(math.abs(p:GetPosition() - x) < 0.001, 'original quest pin uses its supplied location')
    end
"#;

#[test]
fn map_changes_request_and_display_two_quest_line_offers() {
    run_map(&map_case(&format!("{QUEST_MAP_ROWS}\n{MAP_REQUEST}")));
}

const MAP_REQUEST: &str = r#"
    SetCVar('minimapTrackedInfov4', Enum.MinimapTrackingFilter.AccountCompletedQuests)
    supply(questRows(a, b))
    open(a)
    expectOffer(80101, 0.31)
    open(b)
    expectOffer(80102, 0.62)
"#;

#[test]
fn account_filter_respects_line_exemption_and_tracking() {
    run_map(&map_case(&format!("{QUEST_MAP_ROWS}\n{ACCOUNT_FILTER}")));
}

const ACCOUNT_FILTER: &str = r#"
    SetCVar('minimapTrackedInfov4', 0)
    supply(questRows(a, b))
    open(a)
    expectOffer(80101, 0.31)
    open(b)
    assert(not offer(), 'non-exempt completed offer is hidden')
    SetCVar('minimapTrackedInfov4', Enum.MinimapTrackingFilter.AccountCompletedQuests)
    open(a)
    open(b)
    expectOffer(80102, 0.62)
"#;

#[test]
fn campaign_chapters_distinguish_future_started_and_completed() {
    with_blizzard_addon_startup_shape(&["Blizzard_FrameXMLUtil"], &[], |env, _| {
        supply_quests(env);
        env.exec(&with_zones(&map_case(CHAPTERS))).unwrap();
    });
}

const CHAPTERS: &str = r#"
    supply([[{"lines":{"71":{"questIDs":[80101]},"72":{"questIDs":[80102]},"73":{"questIDs":[80103],"complete":true}}}]])
    assert(CampaignUtil.GetSingleChapterText(71, 0, true) ~= nil, 'started chapter shown')
    assert(CampaignUtil.GetSingleChapterText(72, 0, true) == nil, 'future chapter hidden')
    local complete = CampaignUtil.GetSingleChapterText(73, 0, true)
    assert(complete and complete:find('ScenarioIcon-Check', 1, true), 'completed chapter gets a check mark')
"#;

fn supply_quests(env: &WowLuaEnv) {
    let first = task(80101, ZONES.0);
    let second = task(80104, ZONES.1);
    let scenario = QuestScenario {
        entries: vec![first.clone(), second.clone()],
        map_tasks: vec![first, second],
        completed: [80103].into_iter().collect(),
        ..QuestScenario::default()
    };
    env.supply_quest_scenario(scenario).unwrap();
}

fn task(id: i32, map: i32) -> QuestLogEntry {
    let mut quest = QuestLogEntry::new_supplied(id, format!("Island survey {id}"), false);
    quest.map_id = Some(map);
    quest.waypoint = Some((0.45, 0.60));
    quest.is_world_quest = true;
    quest.info_flags.is_task = true;
    quest.tag_id = Some(2);
    quest
}

#[test]
fn task_pin_tooltip_displays_two_task_percentages() {
    with_map(|env| {
        supply_quests(env);
        env.exec(&with_zones(&map_case(TASK_PROGRESS))).unwrap();
    });
}

const TASK_PROGRESS: &str = r#"
    local rows = {{text='Survey the island', type='progressbar', finished=false, numFulfilled=1, numRequired=4}}
    A_Admin.SetQuestObjectives(80101, rows, 23)
    A_Admin.SetQuestObjectives(80104, rows, 68)
    local function shownReward(expected)
        for i = 1, GameTooltip:NumLines() do
            local line = _G['GameTooltipTextLeft' .. i]
            if line and line:GetText() == expected then return true end
        end
        return false
    end
    for _, case in ipairs({{a, 80101, 23, 17, 29, 13}, {b, 80104, 68, 59, 61, 47}}) do
        A_Admin.SetQuestRewardFavor(case[2], case[4], case[4])
        A_Admin.SetQuestRewardXP(case[2], case[5], case[6])
        open(case[1])
        local task = pin('WorldMap_WorldQuestPinTemplate')
        assert(task and task.questID == case[2], 'original map shows the task')
        task:GetScript('OnEnter')(task)
        local p = GameTooltip.progressBarPool and GameTooltip.progressBarPool:EnumerateActive()()
        assert(p and p.Bar:GetValue() == case[3], 'original tooltip shows the task percentage')
        local favor = BONUS_OBJECTIVE_HOUSING_FAVOR_FORMAT:format(case[4], HOUSING_DASHBOARD_REWARD_ESTATE_XP)
        assert(shownReward(favor), 'original tooltip shows the supplied favor reward')
        local baseXP = BONUS_OBJECTIVE_EXPERIENCE_FORMAT:format(case[6])
        assert(shownReward(baseXP), 'original tooltip shows the base XP, not the total')
        task:GetScript('OnLeave')(task)
    end
"#;

#[test]
fn bounty_selection_highlights_only_the_matching_world_quest() {
    with_map(|env| {
        supply_quests(env);
        env.exec(&with_zones(&map_case(BOUNTY))).unwrap();
    });
}

const BOUNTY: &str = r#"
    supply([[{"bountyCriteria":{"791":[80101],"792":[80104]}}]])
    open(a)
    WorldMapFrame:TriggerEvent('SetBounty', 791, nil, BountyFrameType.BountyBoard)
    local quest = pin('WorldMap_WorldQuestPinTemplate')
    assert(quest and quest.questID == 80101, 'original map shows the candidate quest')
    assert(quest.AnimatedHighlight and quest.AnimatedHighlight.BackHighlight:IsShown(), 'paired bounty highlights the pin')
    WorldMapFrame:TriggerEvent('SetBounty', 792, nil, BountyFrameType.BountyBoard)
    quest = pin('WorldMap_WorldQuestPinTemplate')
    assert(not quest.AnimatedHighlight or not quest.AnimatedHighlight.BackHighlight:IsShown(), 'unpaired bounty does not highlight the pin')
"#;

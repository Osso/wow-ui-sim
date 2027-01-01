//! Supplied challenge state through the selected original tracker consumers.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use crate::common::blizzard_addon_harness::{
    blizzard_ui_dir, load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
};
use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::QuestRewardItem;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use wow_ui_sim::lua_api::state::ScenarioStep;

fn load_tracker() -> WowLuaEnv {
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    let loaded =
        load_blizzard_addon_closure_into_env(&env, &ui, &["Blizzard_ObjectiveTracker"], &[]);
    assert!(
        loaded
            .iter()
            .any(|name| name == "Blizzard_ObjectiveTracker")
    );
    env.exec(r#"
        assert(ScenarioTimerFrame and ScenarioObjectiveTracker.ChallengeModeBlock)
        assert(ScenarioTimerFrame.CheckTimers == ScenarioTimerMixin.CheckTimers)
        assert(ScenarioObjectiveTracker.ChallengeModeBlock.Activate == ScenarioObjectiveTrackerChallengeModeMixin.Activate)
        local source = debug.getinfo(ScenarioTimerFrame.CheckTimers, 'S').source:gsub('\\', '/')
        assert(source:find('Blizzard_ObjectiveTracker/Blizzard_ScenarioObjectiveTracker.lua', 1, true), source)
    "#).unwrap();
    env
}

const START: &str = r#"
    A_Admin.SetChallengeModeMapInfo(9001, {
        name='Supplied forecast dungeon', id=9001, timeLimit=1500,
        texture=123, backgroundTexture=456, mapID=789,
    })
    A_Admin.StartChallengeRun({mapChallengeModeID=9001, eventMapID=7001, level=12, affixIDs={},
        wasActiveKeystoneCharged=true, numDeaths=2, timeLost=30})
    A_Admin.StartWorldElapsedTimer(1, 'Supplied timer', 1, 120)
"#;

#[test]
fn original_challenge_timer_reads_supplied_run_and_reset() {
    let env = load_tracker();
    env.exec(START).unwrap();
    env.exec(
        r#"
        local block = ScenarioObjectiveTracker.ChallengeModeBlock
        assert(block:IsActive() and block.timerID == 1)
        assert(block.timeLimit == 1500 and block.Level:GetText():find('12', 1, true))
        assert(block.StatusBar:GetValue() == 1380)
        assert(block.deathCount == 2 and block.timeLost == 30)
        assert(not block.wasDepleted)
        A_Admin.SetWorldElapsedTime(1, 345)
        ScenarioTimerFrame:StartTimer(block)
        ScenarioTimerFrame:OnUpdate(0)
        assert(block.StatusBar:GetValue() == 1155)
        A_Admin.ClearChallengeRun()
        assert(not block:IsActive() and not ScenarioTimerFrame:IsShown())
        assert(C_ChallengeMode.GetActiveChallengeMapID() == nil)
        assert(not C_ChallengeMode.IsChallengeModeActive())
        assert(select('#', GetWorldElapsedTimers()) == 0)
    "#,
    )
    .unwrap();
    env.exec(
        r#"
        A_Admin.SetChallengeModeMapInfo(9002, {name='Second supplied dungeon', id=9002,
            timeLimit=1800, texture=321, backgroundTexture=654, mapID=987})
        A_Admin.StartChallengeRun({mapChallengeModeID=9002, eventMapID=7002, level=5, affixIDs={9},
            wasActiveKeystoneCharged=false, numDeaths=1, timeLost=8})
        A_Admin.StartWorldElapsedTimer(2, 'Second timer', 1, 330)
        local block = ScenarioObjectiveTracker.ChallengeModeBlock
        assert(block.timerID == 2 and block.timeLimit == 1800)
        assert(block.StatusBar:GetValue() == 1470)
        assert(block.Level:GetText():find('5', 1, true) and block.wasDepleted)
        assert(block.deathCount == 1 and block.timeLost == 8)
        assert(select(2, C_ChallengeMode.GetActiveKeystoneInfo())[1] == 9)
        A_Admin.CompleteChallengeRun({mapChallengeModeID=9002, level=5,
            time=1234000, onTime=true, keystoneUpgradeLevels=2, practiceRun=false,
            isMapRecord=false, isAffixRecord=false, isEligibleForScore=true, members={}})
        assert(C_ChallengeMode.GetChallengeCompletionInfo().time == 1234000)
        assert(not C_ChallengeMode.IsChallengeModeActive())
        assert(not ScenarioObjectiveTracker.ChallengeModeBlock:IsActive())
    "#,
    )
    .unwrap();
}

#[test]
fn original_scenario_tracker_reads_supplied_scenario_and_step() {
    let env = load_tracker();
    env.exec(
        r#"
        ScenarioObjectiveTracker:InitModule()
        A_Admin.SetScenarioCriteria({
            stepID=1, title='First supplied stage', description='First stage details',
            scenarioName='First supplied scenario', scenarioID=6101,
        }, {})
        assert(C_Scenario.IsInScenario())
        ScenarioObjectiveTracker:LayoutContents()
        assert(ScenarioObjectiveTracker.Header.Text:GetText() == 'First supplied scenario')
        assert(ScenarioObjectiveTracker.StageBlock.Name:GetText() == 'First supplied stage')

        A_Admin.SetScenarioCriteria({
            stepID=2, title='Second supplied stage', description='Second stage details',
            scenarioName='Second supplied scenario', scenarioID=6102,
        }, {})
        assert(C_Scenario.IsInScenario())
        ScenarioObjectiveTracker:LayoutContents()
        assert(ScenarioObjectiveTracker.Header.Text:GetText() == 'Second supplied scenario')
        assert(ScenarioObjectiveTracker.StageBlock.Name:GetText() == 'Second supplied stage')
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_scenario_empty_outputs_are_preserved() {
    let env = load_tracker();
    env.exec(
        r#"
        local function checkTuple(query, ...)
            assert(select('#', query()) == select('#', ...))
            for i = 1, select('#', ...) do
                assert(select(i, query()) == select(i, ...), 'unexpected result '..i)
            end
        end
        local function checkInactive()
            checkTuple(C_Scenario.IsInScenario, false)
            checkTuple(C_Scenario.GetInfo, nil,0,0,0,false,false,false,0,0,0,nil,nil,0)
            checkTuple(C_Scenario.GetStepInfo, nil,nil,0,false,false,false,false,0,nil,nil,nil,nil)
        end
        checkInactive()
        A_Admin.SetScenarioCriteria({stepID=1,title='Stage',description='Details',scenarioID=41,xp=17}, {})
        assert(C_Scenario.IsInScenario())
        A_Admin.ClearChallengeRun()
        checkInactive()
        "#,
    )
    .unwrap();
}

#[test]
fn original_scenario_progress_bar_shows_reward_icon_only_with_bonus_quest() {
    let env = load_tracker();
    env.exec(
        r#"
        A_Admin.SetScenarioCriteria({stepID=1, title='Supplied stage',
            description='Supplied stage details'}, {})
        A_Admin.SetQuestLogEntry(80101, 'Supplied bonus reward quest', false)
        local bar = CreateFrame('Frame', nil, UIParent, 'ScenarioProgressBarTemplate')
        assert(bar.OnGet == ScenarioTrackerProgressBarMixin.OnGet)
        local source = debug.getinfo(bar.OnGet, 'S').source:gsub('\\', '/')
        assert(source:find('Blizzard_ObjectiveTracker/Blizzard_ScenarioObjectiveTracker.lua', 1, true), source)
        function checkIcon(expectedSlot, expectedShown)
            local _, _, _, _, _, currentOnly, _, _, _, _, reward = C_Scenario.GetStepInfo()
            assert(currentOnly == false and reward == expectedSlot)
            bar:OnGet(true, nil)
            assert(bar.Bar.Icon:IsShown() == expectedShown)
            assert(bar.Bar.IconBG:IsShown() == expectedShown)
        end
        checkIcon(0, false)
        "#,
    )
    .unwrap();
    set_scenario_bonus_reward(&env, Some(80101));
    seed_scenario_bonus_reward_item(&env);
    env.exec("checkIcon(80101, true)").unwrap();
    set_scenario_bonus_reward(&env, None);
    env.exec("checkIcon(0, false)").unwrap();
}

fn set_scenario_bonus_reward(env: &WowLuaEnv, reward_quest_id: Option<i32>) {
    env.state().borrow_mut().scenario.steps[0].bonus_reward_quest_id = reward_quest_id;
}

fn seed_scenario_bonus_reward_item(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    let entry = state
        .quest_log_entries
        .entries
        .iter_mut()
        .find(|entry| entry.quest_id == 80101)
        .expect("seeded bonus reward quest");
    entry.reward_items = vec![QuestRewardItem {
        name: "Supplied bonus reward".into(),
        texture: "Interface\\Icons\\INV_Misc_01".into(),
        count: 1,
        quality: 1,
        is_usable: true,
        item_id: None,
    }];
}

#[test]
fn scenario_get_step_info_returns_explicit_current_and_unknown_steps() {
    let env = load_tracker();
    env.exec(
        r#"
        A_Admin.SetScenarioCriteria({stepID=11, title='Earlier supplied stage',
            description='Earlier stage details'}, {
            {criteriaID=1101, description='Earlier objective', quantityString='0'},
        })
        A_Admin.SetScenarioCriteria({stepID=12, title='Current supplied stage',
            description='Current stage details'}, {
            {criteriaID=1201, description='Current objective', quantityString='0'},
            {criteriaID=1202, description='Second current objective', quantityString='1'},
        })
        local explicitTitle, explicitDescription, explicitCount = C_Scenario.GetStepInfo(11)
        assert(explicitTitle == 'Earlier supplied stage')
        assert(explicitDescription == 'Earlier stage details' and explicitCount == 1)
        local nilTitle, nilDescription, nilCount = C_Scenario.GetStepInfo(nil)
        assert(nilTitle == 'Current supplied stage')
        assert(nilDescription == 'Current stage details' and nilCount == 2)
        local omittedTitle, _, omittedCount = C_Scenario.GetStepInfo()
        assert(omittedTitle == 'Current supplied stage' and omittedCount == 2)
        local unknownTitle, _, unknownCount = C_Scenario.GetStepInfo(999)
        assert(unknownTitle == nil and unknownCount == 0)
        local afterTitle, _, afterCount = C_Scenario.GetStepInfo(nil)
        assert(afterTitle == 'Current supplied stage' and afterCount == 2)
        -- The second of two stages.
        assert(select(2, C_Scenario.GetInfo()) == 2)
        "#,
    )
    .unwrap();
}

/// Clean room answer 349, part 1: the tracker reads `spellName` and `spellIcon`.
#[test]
fn original_scenario_tracker_shows_the_name_and_icon_of_a_step_spell() {
    let env = load_tracker();
    env.state().borrow_mut().scenario_presentation.step_spells = [(1, vec![133])].into();
    env.exec(
        r#"
        A_Admin.SetScenarioCriteria({stepID=1, title='Supplied stage',
            description='Supplied stage details'}, {})
        local tracker = ScenarioObjectiveTracker
        tracker:InitModule()
        tracker.spellFramePool:ReleaseAll()
        tracker.ObjectivesBlock:Reset()
        tracker:AddSpells((select(9, C_Scenario.GetStepInfo())))
        assert(tracker.spellFramePool:GetNumActive() == 1)
        local spellFrame = tracker.spellFramePool:EnumerateActive()()
        local name, icon = C_Spell.GetSpellName(133), C_Spell.GetSpellTexture(133)
        assert(type(name) == 'string' and name ~= '' and type(icon) == 'number')
        assert(spellFrame.SpellName:GetText() == name, spellFrame.SpellName:GetText())
        assert(spellFrame.SpellButton.spellID == 133)
        assert(spellFrame.SpellButton.Icon:GetTexture() == icon, spellFrame.SpellButton.Icon:GetTexture())
        "#,
    )
    .unwrap();
}

#[test]
fn original_scenario_criteria_render_order_quantity_and_completion() {
    let env = load_tracker();
    env.exec(r#"
        ScenarioObjectiveTracker:InitModule()
        A_Admin.SetScenarioCriteria({stepID=1, title='Fixture stage', description='Fixture objectives'}, {
            {criteriaID=901, description='First boss', criteriaType=165, quantity=0, totalQuantity=1, quantityString='0'},
            {criteriaID=902, description='Enemy forces', quantity=25, totalQuantity=100,
                quantityString='25%', isWeightedProgress=true},
        })
        assert(ScenarioObjectiveTracker:ShouldShowCriteria() == true)
        local block = ScenarioObjectiveTracker.ObjectivesBlock
        -- Blizzard_ScenarioObjectiveTracker.lua resets the block before every UpdateCriteria.
        block:Reset()
        ScenarioObjectiveTracker:UpdateCriteria(C_ScenarioInfo.GetScenarioStepInfo().numCriteria)
        assert(block:GetExistingLine(1).Text:GetText() == '0/1 First boss')
        assert(block:GetExistingLine(2).Text:GetText() == 'Enemy forces')
        assert(block:GetExistingLine(2).progressBar.Bar:GetValue() == 25)
        assert(C_ScenarioInfo.GetCriteriaInfo(2).quantityString == '25%')
        assert(C_ScenarioInfo.GetCriteriaInfoByStep(1, 1).criteriaID == 901)
        A_Admin.SetScenarioCriteria({stepID=1, title='Fixture stage', description='Fixture objectives'}, {
            {criteriaID=901, description='First boss', criteriaType=165, quantity=1, totalQuantity=1, quantityString='1', completed=true},
            {criteriaID=902, description='Enemy forces', quantity=70, totalQuantity=100,
                quantityString='70%', isWeightedProgress=true},
        })
        block:Reset()
        ScenarioObjectiveTracker:UpdateCriteria(2)
        assert(block:GetExistingLine(1).Text:GetText() == '1/1 First boss')
        assert(block:GetExistingLine(2).progressBar.Bar:GetValue() == 70)
        assert(C_ScenarioInfo.GetCriteriaInfo(1).completed)
        assert(C_ScenarioInfo.GetCriteriaInfo(2).quantity == 70)
        assert(C_ScenarioInfo.GetCriteriaInfo(3) == nil)
        local row = C_ScenarioInfo.GetCriteriaInfo(2)
        row.quantity = 999
        assert(C_ScenarioInfo.GetCriteriaInfo(2).quantity == 70)
        assert(C_Scenario.GetCriteriaInfo == nil and C_Scenario.GetCriteriaInfoByStep == nil)
    "#).unwrap();
    let independent = WowLuaEnv::new().unwrap();
    independent.exec("assert(C_ScenarioInfo.GetCriteriaInfo(1) == nil); assert(C_ChallengeMode.GetActiveChallengeMapID() == nil)").unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
fn load_challenges_ui() -> WowLuaEnv {
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    // SharedXML is eager at startup; load its TOC closure before ChallengesUI.
    let startup = load_blizzard_addon_closure_into_env(&env, &ui, &["Blizzard_SharedXML"], &[]);
    assert!(startup.iter().any(|name| name == "Blizzard_SharedXML"));
    let loaded = load_blizzard_addon_closure_into_env(&env, &ui, &["Blizzard_ChallengesUI"], &[]);
    assert!(loaded.iter().any(|name| name == "Blizzard_ChallengesUI"));
    env
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
fn supply_display_season_maps(env: &WowLuaEnv, season_id: u32) {
    env.exec(&format!(
        r#"
        A_Admin.SetCurrentDisplaySeasonID({season_id})
        assert(C_SeasonInfo.GetCurrentDisplaySeasonID() == {season_id})
        A_Admin.SetPlayerLevel(GetMaxLevelForPlayerExpansion())
        local mapIDs = C_ChallengeMode.GetMapTable()
        assert(#mapIDs == 8)
        for _, mapID in ipairs(mapIDs) do
            A_Admin.SetChallengeModeMapInfo(mapID, {{name='Season map '..mapID, id=mapID,
                timeLimit=1500, texture=mapID + 1000, backgroundTexture=mapID + 2000, mapID=mapID}})
        end
    "#
    ))
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
fn challenge_icon_map_ids_for_display_season(env: &WowLuaEnv, season_id: u32) -> String {
    supply_display_season_maps(env, season_id);
    let ui = blizzard_ui_dir();
    let challenges_ui_toc = ui.join("Blizzard_ChallengesUI/Blizzard_ChallengesUI_Mainline.toc");
    load_addon(&env.loader_env(), &challenges_ui_toc).expect("Blizzard_ChallengesUI should load");
    env.eval(
        r#"
        PVEFrame_ShowFrame('ChallengesFrame')
        assert(PVEFrame:IsShown() and ChallengesFrame:IsShown())
        local ids = {}
        for _, icon in ipairs(ChallengesFrame.DungeonIcons) do
            ids[#ids + 1] = icon.mapID
        end
        table.sort(ids)
        return table.concat(ids, ',')
    "#,
    )
    .unwrap()
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
prefork_full_ui_case! {
fn original_challenges_panel_uses_display_season_34_maps(env: &WowLuaEnv) {
    let ids = challenge_icon_map_ids_for_display_season(env, 34);
    assert_eq!(ids, "161,239,402,556,557,558,559,560");
}
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
prefork_full_ui_case! {
fn original_challenges_panel_uses_display_season_37_maps(env: &WowLuaEnv) {
    let default_season: i32 = env
        .eval("return C_SeasonInfo.GetCurrentDisplaySeasonID()")
        .unwrap();
    assert_eq!(default_season, 37);
    let ids = challenge_icon_map_ids_for_display_season(env, 37);
    assert_eq!(ids, "249,250,399,584,585,586,587,588");
}
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn original_challenges_dungeon_icon_reads_supplied_map_metadata() {
    let env = load_challenges_ui();
    env.exec(
        r#"
        local icon = CreateFrame('Frame', nil, UIParent, 'ChallengesDungeonIconFrameTemplate')
        assert(icon.SetUp == ChallengesDungeonIconMixin.SetUp)
        local source = debug.getinfo(icon.SetUp, 'S').source:gsub('\\\\', '/')
        assert(source:find('Blizzard_ChallengesUI/', 1, true), source)
        A_Admin.SetChallengeModeMapInfo(9001, {name='First supplied dungeon', id=9001,
            timeLimit=1500, texture=123, backgroundTexture=456, mapID=789})
        icon:SetUp({id=9001, level=12}, true)
        assert(icon.Icon:GetTexture() == 123 and icon.HighestLevel:GetText() == '12')
        A_Admin.SetChallengeModeMapInfo(9001, {name='Changed supplied dungeon', id=9001,
            timeLimit=1800, texture=321, backgroundTexture=654, mapID=987})
        icon:SetUp({id=9001, level=5}, true)
        assert(icon.Icon:GetTexture() == 321 and icon.HighestLevel:GetText() == '5')
        local name, id, limit, texture, background, map = C_ChallengeMode.GetMapUIInfo(9001)
        assert(name == 'Changed supplied dungeon' and id == 9001 and limit == 1800)
        assert(texture == 321 and background == 654 and map == 987)
    "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
fn load_map_icon() -> WowLuaEnv {
    let env = load_challenges_ui();
    env.exec(r#"
        icon = CreateFrame('Frame', nil, UIParent, 'ChallengesDungeonIconFrameTemplate')
        assert(icon.SetUp == ChallengesDungeonIconMixin.SetUp)
        local source = debug.getinfo(icon.SetUp, 'S').source:gsub('\\', '/')
        assert(source:find('Blizzard_ChallengesUI/', 1, true), source)
        -- FileDataIDs: committed listfile, achievement_bg_wineos_underxminutes and challenges-background.
        function suppliedMap()
            return {name='Supplied dungeon', id=9001, timeLimit=1500,
                texture=236393, backgroundTexture=629538, mapID=789}
        end
        A_Admin.SetChallengeModeMapInfo(9001, {name='Previous dungeon', id=9002,
            timeLimit=1800, backgroundTexture=627119, mapID=790})
        local name, id, limit, texture, background, map = C_ChallengeMode.GetMapUIInfo(9001)
        assert(name == 'Previous dungeon' and id == 9002 and limit == 1800)
        assert(texture == nil and background == 627119 and map == 790)
        icon:SetUp({id=9001, level=5}, true)
        assert(icon.Icon:GetTexture() == nil and icon.HighestLevel:GetText() == '5')
        A_Admin.SetChallengeModeMapInfo(9001, suppliedMap())
        function checkSuppliedMap()
            local name, id, limit, texture, background, map = C_ChallengeMode.GetMapUIInfo(9001)
            assert(name == 'Supplied dungeon' and id == 9001 and limit == 1500)
            assert(texture == 236393 and background == 629538 and map == 789)
            icon:SetUp({id=9001, level=12}, true)
            assert(icon.Icon:GetTexture() == 236393 and icon.HighestLevel:GetText() == '12')
        end
        checkSuppliedMap()
    "#).unwrap();
    env
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn original_map_icon_accepts_omitted_texture_and_supplied_background() {
    let env = load_map_icon();
    env.exec(
        r#"
        local row = suppliedMap()
        row.texture = nil
        A_Admin.SetChallengeModeMapInfo(9001, row)
        local name, id, limit, texture, background, map = C_ChallengeMode.GetMapUIInfo(9001)
        assert(name == row.name and id == row.id and limit == row.timeLimit and map == row.mapID)
        assert(texture == nil and background == 629538)
        assert(select('#', C_ChallengeMode.GetMapUIInfo(9001)) == 6)
        icon:SetUp({id=9001, level=5}, true)
        assert(icon.Icon:GetTexture() == nil and icon.HighestLevel:GetText() == '5')
        A_Admin.SetChallengeModeMapInfo(9001, suppliedMap())
        checkSuppliedMap()
    "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn original_map_icon_preserves_map_after_named_missing_background_error() {
    let env = load_map_icon();
    env.exec(r#"
        local row = suppliedMap()
        row.backgroundTexture = nil
        local ok, message = pcall(A_Admin.SetChallengeModeMapInfo, 9001, row)
        assert(not ok)
        assert(message:find('mapInfo.backgroundTexture: expected number, got nil', 1, true), message)
        assert(not message:find('argument -1', 1, true), message)
        checkSuppliedMap()
    "#).unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn original_map_icon_preserves_map_after_named_invalid_field_errors() {
    let env = load_map_icon();
    env.exec(r#"
        local function reject(field, value, expected)
            local row = suppliedMap()
            row[field] = value
            local ok, message = pcall(A_Admin.SetChallengeModeMapInfo, 9001, row)
            assert(not ok, field)
            assert(message:find('mapInfo.'..field..': '..expected, 1, true), message)
            assert(not message:find('argument -1', 1, true), message)
            checkSuppliedMap()
        end
        for _, field in ipairs({'name', 'id', 'timeLimit', 'texture', 'backgroundTexture', 'mapID'}) do
            local expectedType = field == 'name' and 'string' or 'number'
            reject(field, false, 'expected '..expectedType..', got boolean')
            if field ~= 'texture' then
                reject(field, nil, 'expected '..expectedType..', got nil')
            end
        end
        reject('timeLimit', -1, 'supplied seconds must be finite and nonnegative')
        reject('timeLimit', math.huge, 'supplied seconds must be finite and nonnegative')
        reject('id', 1.5, 'expected integer, got non-integer number')
        reject('mapID', 2147483648, 'expected i32')
        local ok, message = pcall(A_Admin.SetChallengeModeMapInfo, 9001, false)
        assert(not ok and message:find('mapInfo: expected table, got boolean', 1, true), message)
        checkSuppliedMap()
    "#).unwrap();
}

#[test]
fn challenge_admin_events_observe_updated_state_and_reject_invalid_input() {
    let env = WowLuaEnv::new().unwrap();
    let errors_before = env.state().borrow().lua_errors.len();
    env.exec(r#"
        local events = {}
        local f = CreateFrame('Frame')
        for _, event in ipairs({'CHALLENGE_MODE_START', 'WORLD_STATE_TIMER_START', 'SCENARIO_CRITERIA_UPDATE', 'CHALLENGE_MODE_RESET', 'CHALLENGE_MODE_COMPLETED'}) do f:RegisterEvent(event) end
        f:SetScript('OnEvent', function(_, event, id)
            events[#events+1] = event
            if event == 'CHALLENGE_MODE_START' then assert(id == 7001 and C_ChallengeMode.GetActiveChallengeMapID() == 9001)
            elseif event == 'WORLD_STATE_TIMER_START' then
                assert(id == 1 and GetWorldElapsedTimers() == 1)
                local name, elapsed, kind = GetWorldElapsedTime(id)
                assert(name == 'Supplied timer' and elapsed == 120 and kind == 1)
            elseif event == 'SCENARIO_CRITERIA_UPDATE' then assert(id == 901 and C_ScenarioInfo.GetCriteriaInfo(1).quantity == 7)
            else assert(id == 7001 and not C_ChallengeMode.IsChallengeModeActive()) end
        end)
        A_Admin.StartChallengeRun({mapChallengeModeID=9001, eventMapID=7001, level=2, affixIDs={9,10}, wasActiveKeystoneCharged=false, numDeaths=0, timeLost=0})
        local level, affixes, charged = C_ChallengeMode.GetActiveKeystoneInfo()
        assert(level == 2 and #affixes == 2 and affixes[2] == 10 and charged == false)
        affixes[1] = 999
        assert(select(2, C_ChallengeMode.GetActiveKeystoneInfo())[1] == 9)
        A_Admin.StartWorldElapsedTimer(1, 'Supplied timer', 1, 120)
        A_Admin.AdvanceWorldElapsedTime(1, 10)
        assert(select(2, GetWorldElapsedTime(1)) == 130)
        A_Admin.SetScenarioCriteria({stepID=1, title='Supplied', description='Supplied'}, {{criteriaID=901, description='Supplied', quantity=7, quantityString='7'}})
        A_Admin.ClearChallengeRun()
        assert(table.concat(events, ',') == 'CHALLENGE_MODE_START,WORLD_STATE_TIMER_START,SCENARIO_CRITERIA_UPDATE,CHALLENGE_MODE_RESET')
        assert(not pcall(A_Admin.AdvanceWorldElapsedTime, 1, -1))
        assert(not pcall(A_Admin.StartWorldElapsedTimer, 1, 'bad', 1, 0))
    "#).unwrap();
    assert_eq!(env.state().borrow().lua_errors.len(), errors_before);
}

/// Client keystone globals have three writers and no reader derives them from
/// run activity: the run-start applicator copies the decoded values, and the
/// reset input stores zero unless its skip bit is set. Run clear and completion
/// only remove run bookkeeping, so the getter keeps reporting the applied values
/// until a reset runs. Pinned consumers that read the getter outside a run agree:
/// `Blizzard_Reports.lua:339-341` builds the encounter report from the current
/// values, and `UnitPopupSharedButtonMixins.lua:1190-1195` reads the charged byte
/// to enable the challenge-mode reset button.
#[test]
fn keystone_globals_survive_run_end_and_only_the_reset_input_zeroes_them() {
    let env = WowLuaEnv::new().unwrap();
    let errors_before = env.state().borrow().lua_errors.len();
    env.exec(
        r#"
        local function read()
            assert(select('#', C_ChallengeMode.GetActiveKeystoneInfo()) == 3)
            local level, affixes, charged = C_ChallengeMode.GetActiveKeystoneInfo()
            assert(type(affixes) == 'table')
            return level, table.concat(affixes, ','), charged
        end
        local level, affixes, charged = read()
        assert(level == 0 and affixes == '' and charged == false)
        A_Admin.StartChallengeRun({mapChallengeModeID=9001, eventMapID=7001, level=14,
            affixIDs={9,10,11,12}, wasActiveKeystoneCharged=true, numDeaths=0, timeLost=0})
        level, affixes, charged = read()
        assert(level == 14 and affixes == '9,10,11,12' and charged == true)
        A_Admin.ClearChallengeRun()
        assert(C_ChallengeMode.GetActiveChallengeMapID() == nil)
        level, affixes, charged = read()
        assert(level == 14 and affixes == '9,10,11,12' and charged == true)
        A_Admin.StartChallengeRun({mapChallengeModeID=9002, eventMapID=7002, level=6,
            affixIDs={3,0,7}, wasActiveKeystoneCharged=false, numDeaths=1, timeLost=5})
        level, affixes, charged = read()
        assert(level == 6 and affixes == '3' and charged == false)
        A_Admin.ResetActiveKeystoneInfo(true)
        level, affixes, charged = read()
        assert(level == 6 and affixes == '3' and charged == false)
        A_Admin.CompleteChallengeRun({mapChallengeModeID=9002, level=6,
            time=1234000, onTime=true, keystoneUpgradeLevels=1, practiceRun=false,
            isMapRecord=false, isAffixRecord=false, isEligibleForScore=true, members={}})
        assert(not C_ChallengeMode.IsChallengeModeActive())
        level, affixes, charged = read()
        assert(level == 6 and affixes == '3' and charged == false)
        A_Admin.ResetActiveKeystoneInfo()
        level, affixes, charged = read()
        assert(level == 0 and affixes == '' and charged == false)
    "#,
    )
    .unwrap();
    assert_eq!(env.state().borrow().lua_errors.len(), errors_before);
}

#[test]
fn original_scenario_tracker_reads_supplied_criteria_visibility_on_init() {
    let env = load_tracker();
    env.exec(
        r#"
        A_Admin.SetScenarioCriteriaShown(false)
        assert(C_Scenario.ShouldShowCriteria() == false)
        ScenarioObjectiveTracker:InitModule()
        assert(ScenarioObjectiveTracker:ShouldShowCriteria() == false)
        A_Admin.SetScenarioCriteriaShown(true)
        assert(C_Scenario.ShouldShowCriteria() == true)
        ScenarioObjectiveTracker:InitModule()
        assert(ScenarioObjectiveTracker:ShouldShowCriteria() == true)
    "#,
    )
    .unwrap();
    let independent = WowLuaEnv::new().unwrap();
    let shown: bool = independent
        .eval("return C_Scenario.ShouldShowCriteria()")
        .unwrap();
    assert!(shown, "criteria default to shown in a fresh environment");
}

#[test]
fn scenario_should_show_criteria_returns_one_boolean_independent_of_scenario() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(select('#', C_Scenario.ShouldShowCriteria()) == 1)
        assert(C_Scenario.ShouldShowCriteria() == true)
        -- One process-wide flag: a new step does not change it, a new scenario ID shows the criteria.
        A_Admin.SetScenarioCriteria({stepID=1, title='Fixture stage', description='Fixture objectives'},
            {{criteriaID=901, description='First boss', quantity=0, totalQuantity=1, quantityString='0'}})
        assert(select('#', C_Scenario.ShouldShowCriteria()) == 1)
        assert(C_Scenario.ShouldShowCriteria() == true)
        A_Admin.SetScenarioCriteriaShown(false)
        assert(select('#', C_Scenario.ShouldShowCriteria()) == 1)
        assert(C_Scenario.ShouldShowCriteria() == false)
        A_Admin.SetScenarioCriteria({stepID=2, title='Second stage', description='Second objectives'},
            {{criteriaID=902, description='Second boss', quantity=1, totalQuantity=1, quantityString='1'}})
        assert(C_Scenario.ShouldShowCriteria() == false)
        A_Admin.SetScenarioCriteria({stepID=3, scenarioID=77, title='New scenario', description=''}, {})
        assert(C_Scenario.ShouldShowCriteria() == true)
        A_Admin.SetScenarioCriteriaShown(false)
        A_Admin.ClearChallengeRun()
        assert(C_Scenario.ShouldShowCriteria() == false)
        A_Admin.SetScenarioCriteriaShown(true)
        assert(C_Scenario.ShouldShowCriteria() == true)
    "#,
    )
    .unwrap();
}

// Camelot excludes GroupFinder/PVEFrame, the original title consumer.
#[cfg(feature = "client-retail")]
#[test]
fn original_challenges_title_uses_supplied_expansion_and_local_season() {
    let env = crate::common::panel_fixtures::setup_env();
    let ui = blizzard_ui_dir();
    load_addon(
        &env.loader_env(),
        &ui.join("Blizzard_GroupFinder/Blizzard_GroupFinder_Mainline.toc"),
    )
    .expect("GroupFinder loads");
    load_addon(
        &env.loader_env(),
        &ui.join("Blizzard_ChallengesUI/Blizzard_ChallengesUI_Mainline.toc"),
    )
    .expect("ChallengesUI loads");
    let title = || {
        env.eval::<String>(
            "ChallengesFrame:UpdateTitle(); return PVEFrame:GetTitleText():GetText()",
        )
        .unwrap()
    };
    assert_eq!(title(), "Mythic+ Dungeons (Midnight Season 1)");
    env.exec("A_Admin.SetMythicPlusTitleSeason(10, 3)").unwrap();
    assert_eq!(title(), "Mythic+ Dungeons (The War Within Season 3)");
    env.exec("A_Admin.SetMythicPlusTitleSeason(11, 2)").unwrap();
    assert_eq!(title(), "Mythic+ Dungeons (Midnight Season 2)");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_proving_grounds_tracker_displays_supplied_waves() {
    use wow_ui_sim::lua_api::state::ProvingGroundsWave;
    for (wave, max, duration) in [(2, 5, 40), (6, 8, 55)] {
        let env = load_tracker();
        env.exec(PROVING_GROUNDS_CASE).unwrap();
        env.state()
            .borrow_mut()
            .scenario_presentation
            .proving_grounds = Some(ProvingGroundsWave {
            current_wave: wave,
            max_wave: max,
            medal_index: 1,
            duration_seconds: f64::from(duration),
        });
        env.exec(&format!("CheckProvingGrounds({wave}, {max}, {duration})"))
            .unwrap();
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const PROVING_GROUNDS_CASE: &str = r#"
    function CheckProvingGrounds(wave, maxWave, duration)
    A_Admin.StartWorldElapsedTimer(1, 'Wave timer', Enum.WorldElapsedTimerTypes.ProvingGround, 3)
    ScenarioTimerFrame:CheckTimers(1)
    local block = ScenarioObjectiveTracker.ProvingGroundsBlock
    assert(block:IsActive() and block.Wave:GetText() == GENERIC_FRACTION_STRING:format(wave, maxWave))
    assert(block.StatusBar:GetValue() == duration - 3)
    end
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn supply_bonus_step(env: &WowLuaEnv, step_id: i32) {
    let mut sim = env.state().borrow_mut();
    sim.scenario.in_scenario = true;
    sim.scenario.steps.push(ScenarioStep {
        step_id,
        title: "Bonus".into(),
        description: String::new(),
        num_criteria: 0,
        completed: false,
        is_bonus_step: true,
        bonus_reward_quest_id: None,
    });
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_bonus_tracker_records_only_superseded_steps() {
    let env = load_tracker();
    env.exec(
        r#"
        function CheckSupersededStep(step)
            local tracker = CreateFromMixins(BonusObjectiveTrackerMixin)
            tracker.completedSupersededObjectives = {}
            local block = CreateFrame('Frame')
            block.id = -step - 2
            tracker:OnFreeBlock(block)
            block.id = -step
            tracker:OnFreeBlock(block)
            assert(#tracker.completedSupersededObjectives == 1)
            assert(tracker.completedSupersededObjectives[1] == step)
        end
    "#,
    )
    .unwrap();
    for step in [704, 805] {
        // A pair counts only while the replaced step is an active bonus step.
        supply_bonus_step(&env, step);
        env.state()
            .borrow_mut()
            .scenario_presentation
            .superseded_objectives = vec![(step + 1, step)];
        env.exec(&format!("CheckSupersededStep({step})")).unwrap();
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn original_quest_item_range_indicator_uses_supplied_state() {
    let env = load_tracker();
    env.exec("A_Admin.SetQuestLogEntry(880101, 'Supplied quest', false)")
        .unwrap();
    let index: i32 = env
        .eval("return C_QuestLog.GetLogIndexForQuestID(880101)")
        .unwrap();
    seed_quest_range_item(&env, index);
    env.exec(QUEST_ITEM_RANGE_SETUP).unwrap();
    for (in_range, red, green) in [(false, 255, 26), (true, 153, 153)] {
        env.state()
            .borrow_mut()
            .quest_log_entries
            .quest_special_item_inputs
            .special_item_in_range
            .insert(index, in_range);
        env.exec("RangeProbe.rangeTimer = 0; RangeProbe:OnUpdate(0.1)")
            .unwrap();
        let (r, g): (f64, f64) = env
            .eval("return RangeProbe.HotKey:GetVertexColor()")
            .unwrap();
        let byte = |channel: f64| (channel * 255.0).round() as u8;
        assert_eq!((byte(r), byte(g)), (red, green));
    }
}

#[cfg(feature = "client-retail")]
fn seed_quest_range_item(env: &WowLuaEnv, index: i32) {
    env.state()
        .borrow_mut()
        .quest_log_entries
        .quest_special_item_inputs
        .special_item_charges
        .insert(index, 3);
    env.exec(&format!(
        "QuestRangeIndex = {index}; A_Admin.SetQuestLogSpecialItem(QuestRangeIndex, 6948)"
    ))
    .unwrap();
}

#[cfg(feature = "client-retail")]
const QUEST_ITEM_RANGE_SETUP: &str = r#"
    RangeProbe = CreateFrame('Button', nil, UIParent, 'QuestObjectiveItemButtonTemplate')
    RangeProbe:SetAttribute('questLogIndex',QuestRangeIndex)
    RangeProbe.charges = select(3,GetQuestLogSpecialItemInfo(QuestRangeIndex))
    assert(RangeProbe.charges == 3)
"#;

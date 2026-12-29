//! The stock Mists consumers of `C_Scenario`: watch frame, completion alert, proving
//! grounds timer and World Map. Contract: docs/specs/scenario-presentation.md.
#![cfg(feature = "client-mists")]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{
    ProvingGroundsWave, ScenarioMapIcon, ScenarioMapPois, ScenarioStep,
};

fn run(env: &WowLuaEnv, script: &str) {
    env.exec(script).unwrap();
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

const SECOND_STAGE: &str = r#"
    A_Admin.SetScenarioCriteria(
        {stepID = 2, title = "Hold the gate", description = "Second", scenarioName = "The Siege"},
        {{criteriaID = 21, description = "Waves held", quantityString = "3", quantity = 3, totalQuantity = 5}})
"#;
/// The record of the scenario has two stages before the player reaches the second one.
fn supply_second_stage_record(env: &WowLuaEnv) {
    let mut second = bonus_step(2, None);
    second.is_bonus_step = false;
    env.state().borrow_mut().scenario.steps.push(second);
}

const FIRST_STAGE: &str = r#"
    A_Admin.SetScenarioCriteria(
        {stepID = 1, title = "Reach the gate", description = "First", scenarioName = "The Siege"},
        {{criteriaID = 11, description = "Guards slain", quantityString = "2", quantity = 2, totalQuantity = 4}})
"#;

#[test]
fn the_watch_frame_shows_the_current_stage_and_its_criteria() {
    let env = classic_env();
    run(&env, "assert(not WatchFrameScenarioFrame:IsShown())");
    supply_second_stage_record(&env);
    run(&env, FIRST_STAGE);
    run(
        &env,
        r#"
        local header = WatchFrameScenarioFrame.ScrollChild.BlockHeader
        assert(WatchFrameScenarioFrame:IsShown())
        assert(header.stageLevel:GetText() == SCENARIO_STAGE:format(1), header.stageLevel:GetText())
        assert(header.stageName:GetText() == "Reach the gate")
        assert(WatchFrameScenarioLine1.text:GetText() == "2/4 Guards slain")
        assert(not WatchFrameScenarioBonusHeader:IsShown())
        "#,
    );
    run(&env, SECOND_STAGE);
    // The first stage slides out and the second one in; only then its criteria are shown.
    run(
        &env,
        "A_Admin.SetManualClock(100) for _ = 1, 8 do A_Admin.AdvanceTime(1) end",
    );
    run(
        &env,
        r#"
        local header = WatchFrameScenarioFrame.ScrollChild.BlockHeader
        assert(header.stageLevel:GetText() == SCENARIO_STAGE_FINAL, header.stageLevel:GetText())
        assert(header.stageName:GetText() == "Hold the gate")
        assert(WatchFrameScenarioLine1.text:GetText() == "3/5 Waves held")
        A_Admin.ClearChallengeRun()
        assert(not WatchFrameScenarioFrame:IsShown())
        "#,
    );
}

/// The stock frame has the event branch, but no Mists file registers the event.
const COMPLETION_CHECK: &str = r#"
    A_Admin.SetLfgCompletionReward([[{"name":"Supplied completion","typeId":1,"subtypeId":2,
        "icon":134400,"moneyBase":0,"moneyVar":0,"experienceBase":0,"experienceVar":0,
        "numStrangers":0,"rewards":[]}]])
    AlertFrame:SetAlertsEnabled(false, "scenario fixture")
    -- Each queue holds one alert, and a new one replaces it (`SetAlwaysReplace`), so count the calls.
    local scenarios, dungeons = 0, 0
    hooksecurefunc(ScenarioAlertSystem, "AddAlert", function() scenarios = scenarios + 1 end)
    hooksecurefunc(DungeonCompletionAlertSystem, "AddAlert", function() dungeons = dungeons + 1 end)
    function CheckCompletionAlert(isScenario)
        scenarios, dungeons = 0, 0
        AlertFrame:OnEvent("LFG_COMPLETION_REWARD")
        assert(scenarios == (isScenario and 1 or 0), scenarios)
        assert(dungeons == (isScenario and 0 or 1), dungeons)
    end
"#;

#[test]
fn the_completion_alert_follows_the_scenario_state() {
    let env = classic_env();
    run(&env, COMPLETION_CHECK);
    run(&env, "CheckCompletionAlert(false)");
    run(&env, FIRST_STAGE);
    run(&env, "CheckCompletionAlert(true)");
    env.state().borrow_mut().scenario.scenario_type = 3; // a dungeon of the Scenario table
    run(&env, "CheckCompletionAlert(false)");
}

#[test]
fn the_proving_grounds_timer_shows_the_wave() {
    let env = classic_env();
    run(
        &env,
        "assert(select(4, C_Scenario.GetProvingGroundsInfo()) == 0) \
         assert(not pcall(A_Admin.StartWorldElapsedTimer, 7, 'Wave', 2, 3))",
    );
    env.state()
        .borrow_mut()
        .scenario_presentation
        .proving_grounds = Some(ProvingGroundsWave {
        medal_index: 1,
        current_wave: 2,
        max_wave: 5,
        duration_seconds: 40.0,
    });
    run(
        &env,
        r#"
        A_Admin.StartWorldElapsedTimer(7, "Wave", Enum.WorldElapsedTimerTypes.ProvingGround, 3)
        local frame = WorldStateProvingGroundsFrame
        assert(frame.timerID == 7)
        assert(frame.Wave:GetText() == GENERIC_FRACTION_STRING:format(2, 5))
        assert(frame.statusBar:GetValue() == 37)
        "#,
    );
}

#[test]
fn the_world_map_opens_in_a_scenario_and_places_its_icon() {
    let env = classic_env();
    run(&env, FIRST_STAGE);
    run(
        &env,
        "ShowUIPanel(WorldMapFrame) assert(WorldMapFrame:IsShown())",
    );
    let map: i32 = env.eval("return WorldMapFrame:GetMapID()").unwrap();
    let icon = ScenarioMapIcon {
        x: 0.25,
        y: 0.75,
        atlas: "TaxiNode".into(),
        description: "An objective".into(),
    };
    env.state()
        .borrow_mut()
        .scenario_presentation
        .map_pois
        .insert(
            map,
            ScenarioMapPois {
                icons: vec![icon],
                ..Default::default()
            },
        );
    run(
        &env,
        r#"
        WorldMapFrame:RefreshAllDataProviders()
        local pin = WorldMapFrame:EnumeratePinsByTemplate("ScenarioPinTemplate")()
        assert(pin, "the scenario icon has no pin")
        local x, y = pin:GetPosition()
        assert(x == 0.25 and y == 0.75)
        "#,
    );
}

fn bonus_step(step_id: i32, reward: Option<i32>) -> ScenarioStep {
    ScenarioStep {
        step_id,
        title: format!("Bonus {step_id}"),
        description: String::new(),
        num_criteria: 1,
        completed: false,
        is_bonus_step: true,
        bonus_reward_quest_id: reward,
    }
}

#[test]
fn the_bonus_queries_read_the_supplied_scenario() {
    let env = classic_env();
    run(
        &env,
        "assert(C_Scenario.ShouldShowCriteria() == true) \
         assert(#C_Scenario.GetBonusSteps() == 0 and #C_Scenario.GetSupersededObjectives() == 0)",
    );
    run(&env, FIRST_STAGE);
    {
        let mut sim = env.state().borrow_mut();
        sim.scenario
            .steps
            .extend([bonus_step(4, Some(35001)), bonus_step(9, None)]);
        sim.scenario_presentation.superseded_objectives = vec![(9, 4)];
    }
    run(
        &env,
        r#"
        local steps, pairsOfSteps = C_Scenario.GetBonusSteps(), C_Scenario.GetSupersededObjectives()
        assert(#steps == 2 and steps[1] == 4 and steps[2] == 9)
        assert(C_Scenario.GetBonusStepRewardQuestID(4) == 35001)
        assert(C_Scenario.GetBonusStepRewardQuestID(9) == 0)
        assert(#pairsOfSteps == 1 and pairsOfSteps[1][1] == 9 and pairsOfSteps[1][2] == 4)

        -- A table of the caller is cleared and used.
        local own = { "old", "old", "old", key = "old" }
        assert(C_Scenario.GetBonusSteps(own) == own and #own == 2 and own.key == nil)
        assert(C_Scenario.GetSupersededObjectives(own) == own and #own == 1 and own[1][1] == 9)
        assert(C_Scenario.GetBonusStepRewardQuestID(999) == 0)
        assert(not pcall(C_Scenario.GetBonusStepRewardQuestID))
        assert(not pcall(C_Scenario.GetBonusStepRewardQuestID, {}))
        "#,
    );
    // The replaced step is no bonus step of the scenario.
    env.state()
        .borrow_mut()
        .scenario_presentation
        .superseded_objectives = vec![(9, 1), (9, 77)];
    run(&env, "assert(#C_Scenario.GetSupersededObjectives() == 0)");
}

const CHECK_TUPLE: &str = r#"
    function CheckTuple(count, expected, ...)
        assert(select('#', ...) == count, select('#', ...))
        for index = 1, count do
            local value = select(index, ...)
            assert(value == expected[index], index .. ": " .. tostring(value))
        end
    end
"#;

#[test]
fn the_results_outside_a_scenario_have_their_exact_count() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(CHECK_TUPLE).unwrap();
    env.exec(
        r#"
        CheckTuple(13, { nil, 0, 0, 0, false, false, false, 0, 0, 0, nil, nil, 0 }, C_Scenario.GetInfo())
        local none = { nil, nil, 0, false, false, false, false, 0 }
        CheckTuple(12, none, C_Scenario.GetStepInfo())
        CheckTuple(12, none, C_Scenario.GetStepInfo(999))
        CheckTuple(1, { false }, C_Scenario.IsInScenario())
        CheckTuple(1, { false }, C_Scenario.TreatScenarioAsDungeon())
        CheckTuple(4, { 0, 0, 0, 0 }, C_Scenario.GetProvingGroundsInfo())
        "#,
    )
    .unwrap();
}

#[test]
fn the_scenario_and_its_steps_have_their_exact_results() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(CHECK_TUPLE).unwrap();
    env.exec(FIRST_STAGE).unwrap();
    {
        let mut sim = env.state().borrow_mut();
        let scenario = &mut sim.scenario;
        (scenario.scenario_id, scenario.flags) = (48, 2);
        (scenario.xp, scenario.money) = (100, 200);
        scenario.scenario_type = 1;
        scenario.texture_kit = "legion".into();
        scenario.steps.push(bonus_step(4, Some(35001)));
    }
    env.exec(
        r#"
        CheckTuple(13, { "The Siege", 1, 1, 2, false, false, false, 100, 200, 1, "UNKNOWN", "legion", 48 },
            C_Scenario.GetInfo())
        local spells = select(9, C_Scenario.GetStepInfo())
        assert(type(spells) == "table" and next(spells) == nil)
        local function withoutSpells(...)
            local results = { ... }
            results[9] = nil
            return unpack(results, 1, select('#', ...))
        end
        CheckTuple(12, { "Reach the gate", "First", 1, false, false, false, false, 0, nil, nil, 0 },
            withoutSpells(C_Scenario.GetStepInfo()))
        CheckTuple(12, { "Bonus 4", "", 1, false, true, false, true, 0, nil, nil, 35001 },
            withoutSpells(C_Scenario.GetStepInfo(4)))
        "#,
    )
    .unwrap();

    // Complete: no stages are left. An open bonus step does not matter.
    env.state().borrow_mut().scenario.steps[0].completed = true;
    env.exec(
        "assert(select(3, C_Scenario.GetInfo()) == 0 and select(7, C_Scenario.GetInfo()) == true)",
    )
    .unwrap();

    // A step ID and a reward are read from the step record, also outside the scenario.
    env.state().borrow_mut().scenario.in_scenario = false;
    env.exec(
        r#"
        assert(C_Scenario.GetStepInfo() == nil and C_Scenario.GetStepInfo(4) == "Bonus 4")
        assert(C_Scenario.GetBonusStepRewardQuestID(4) == 35001 and #C_Scenario.GetBonusSteps() == 0)
        "#,
    )
    .unwrap();
}

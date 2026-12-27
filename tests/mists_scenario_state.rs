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
const FIRST_STAGE: &str = r#"
    A_Admin.SetScenarioCriteria(
        {stepID = 1, title = "Reach the gate", description = "First", scenarioName = "The Siege"},
        {{criteriaID = 11, description = "Guards slain", quantityString = "2", quantity = 2, totalQuantity = 4}})
"#;

#[test]
fn the_watch_frame_shows_the_current_stage_and_its_criteria() {
    let env = classic_env();
    run(&env, "assert(not WatchFrameScenarioFrame:IsShown())");
    run(&env, SECOND_STAGE);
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
    run(
        &env,
        SECOND_STAGE
            .replace("quantity = 3", "quantity = 4")
            .as_str(),
    );
    run(
        &env,
        r#"
        local header = WatchFrameScenarioFrame.ScrollChild.BlockHeader
        assert(header.stageLevel:GetText() == SCENARIO_STAGE_FINAL, header.stageLevel:GetText())
        assert(header.stageName:GetText() == "Hold the gate")
        assert(WatchFrameScenarioLine1.text:GetText() == "4/5 Waves held")
        A_Admin.ClearChallengeRun()
        A_Admin.FireEvent("SCENARIO_UPDATE")
        assert(not WatchFrameScenarioFrame:IsShown())
        "#,
    );
}

const COMPLETION_CHECK: &str = r#"
    A_Admin.SetLfgCompletionReward([[{"name":"Supplied completion","typeId":1,"subtypeId":2,
        "icon":134400,"moneyBase":0,"moneyVar":0,"experienceBase":0,"experienceVar":0,
        "numStrangers":0,"rewards":[]}]])
    AlertFrame:SetAlertsEnabled(false, "scenario fixture")
    function CheckCompletionAlert(isScenario)
        local scenarios = ScenarioAlertSystem:GetNumQueuedAlerts()
        local dungeons = DungeonCompletionAlertSystem:GetNumQueuedAlerts()
        A_Admin.FireEvent("LFG_COMPLETION_REWARD")
        assert(ScenarioAlertSystem:GetNumQueuedAlerts() == scenarios + (isScenario and 1 or 0))
        assert(DungeonCompletionAlertSystem:GetNumQueuedAlerts() == dungeons + (isScenario and 0 or 1))
    end
"#;

#[test]
fn the_completion_alert_follows_the_scenario_state() {
    let env = classic_env();
    run(&env, COMPLETION_CHECK);
    run(&env, "CheckCompletionAlert(false)");
    run(&env, FIRST_STAGE);
    run(&env, "CheckCompletionAlert(true)");
    env.state()
        .borrow_mut()
        .scenario_presentation
        .treat_as_dungeon = true;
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
        assert(C_Scenario.GetBonusStepRewardQuestID(9) == nil)
        assert(#pairsOfSteps == 1 and pairsOfSteps[1][1] == 9 and pairsOfSteps[1][2] == 4)
        "#,
    );
}

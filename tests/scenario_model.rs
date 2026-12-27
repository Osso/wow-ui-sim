//! The one `C_Scenario` model of Retail, PTR, Forever and Mists.
//! Contract: docs/specs/scenario-presentation.md.
#![cfg(scenario_api)]

use crate::common::event_log;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::ScenarioStep;

const CHECK_TUPLE: &str = r#"
    function CheckTuple(count, expected, ...)
        assert(select('#', ...) == count, select('#', ...))
        for index = 1, count do
            local value = select(index, ...)
            assert(value == expected[index], index .. ": " .. tostring(value))
        end
    end
    function SetStep(stepID, scenarioID, failed)
        A_Admin.SetScenarioCriteria(
            { stepID = stepID, title = "Step " .. stepID, description = "", scenarioName = "Siege",
              scenarioID = scenarioID },
            {{ criteriaID = stepID * 10, description = "Goal", quantityString = "0", failed = failed }})
    end
"#;

fn scenario_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(CHECK_TUPLE).unwrap();
    env
}

fn bonus_step(step_id: i32) -> ScenarioStep {
    ScenarioStep {
        step_id,
        title: format!("Bonus {step_id}"),
        description: String::new(),
        num_criteria: 0,
        completed: false,
        is_bonus_step: true,
        bonus_reward_quest_id: None,
    }
}

#[test]
fn the_results_outside_a_scenario_are_the_same_on_all_four_clients() {
    let env = scenario_env();
    let check = r#"
        CheckTuple(13, { nil, 0, 0, 0, false, false, false, 0, 0, 0, nil, nil, 0 }, C_Scenario.GetInfo())
        CheckTuple(12, { nil, nil, 0, false, false, false, false, 0 }, C_Scenario.GetStepInfo())
        CheckTuple(1, { false }, C_Scenario.IsInScenario())
        CheckTuple(1, { false }, C_Scenario.TreatScenarioAsDungeon())
        CheckTuple(4, { 0, 0, 0, 0 }, C_Scenario.GetProvingGroundsInfo())
        CheckTuple(1, { 0 }, C_Scenario.GetBonusStepRewardQuestID(1))
        assert(#C_Scenario.GetBonusSteps() == 0 and #C_Scenario.GetSupersededObjectives() == 0)
    "#;
    env.exec(check).unwrap();
    env.exec("SetStep(1, 48) A_Admin.ClearChallengeRun()")
        .unwrap();
    env.exec(check).unwrap();
}

#[test]
fn the_stage_is_the_order_of_the_step_and_the_area_has_a_name() {
    let env = scenario_env();
    env.exec("SetStep(702, 48) SetStep(705, 48)").unwrap();
    env.state()
        .borrow_mut()
        .scenario
        .steps
        .push(bonus_step(703));
    env.exec(
        r#"
        CheckTuple(3, { "Siege", 2, 2 }, (function(a, b, c) return a, b, c end)(C_Scenario.GetInfo()))
        assert(select(11, C_Scenario.GetInfo()) == "UNKNOWN")
        SetStep(702, 48)
        assert(select(2, C_Scenario.GetInfo()) == 1)
        "#,
    )
    .unwrap();
    env.state().borrow_mut().scenario_presentation.area_name = Some("The Jade Forest".into());
    env.exec("assert(select(11, C_Scenario.GetInfo()) == 'The Jade Forest')")
        .unwrap();
}

#[test]
fn a_failed_criterion_fails_its_step_only() {
    let env = scenario_env();
    env.exec(
        r#"
        SetStep(1, 48, true)
        assert(select(4, C_Scenario.GetStepInfo()) == true)
        assert(C_ScenarioInfo.GetScenarioStepInfo().stepFailed == true)
        SetStep(2, 48)
        assert(select(4, C_Scenario.GetStepInfo()) == false)
        assert(select(4, C_Scenario.GetStepInfo(1)) == true)
        assert(C_ScenarioInfo.GetScenarioStepInfo().stepFailed == false)
        assert(C_ScenarioInfo.GetScenarioStepInfo(1).stepFailed == true)
        "#,
    )
    .unwrap();
}

/// Step 4 belongs to step 1, step 5 to step 2 and step 6 to all steps.
#[test]
fn a_bonus_step_counts_only_while_its_related_step_is_current() {
    let env = scenario_env();
    env.exec("SetStep(1, 48)").unwrap();
    {
        let mut sim = env.state().borrow_mut();
        let steps = [4, 5, 6].map(bonus_step);
        sim.scenario.steps.extend(steps);
        sim.scenario_presentation.related_steps = [(4, 1), (5, 2)].into();
        sim.scenario_presentation.superseded_objectives = vec![(4, 6), (5, 6), (6, 5)];
    }
    env.exec(
        r#"
        function CheckBonus(steps, pairsOfSteps)
            assert(table.concat(C_Scenario.GetBonusSteps(), ",") == steps)
            local found = {}
            for _, pair in ipairs(C_Scenario.GetSupersededObjectives()) do
                found[#found + 1] = pair[1] .. ">" .. pair[2]
            end
            assert(table.concat(found, ",") == pairsOfSteps, table.concat(found, ","))
        end
        function CheckFlags(stepID, bonus, forCurrentStep, shown)
            local _, _, _, _, isBonus, isForCurrentStep, isShown = C_Scenario.GetStepInfo(stepID)
            assert(isBonus == bonus and isForCurrentStep == forCurrentStep and isShown == shown, stepID)
        end
        CheckBonus("4,6", "4>6,6>5")
        CheckFlags(1, false, false, false)
        CheckFlags(4, true, true, true)
        CheckFlags(5, true, false, true)
        CheckFlags(6, true, false, true)
        SetStep(2, 48)
        CheckBonus("5,6", "5>6,6>5")
        CheckFlags(4, true, false, true)
        CheckFlags(5, true, true, true)
        "#,
    )
    .unwrap();
}

#[test]
fn the_spells_are_always_those_of_the_current_step() {
    let env = scenario_env();
    env.exec("SetStep(1, 48) SetStep(2, 48)").unwrap();
    env.state().borrow_mut().scenario_presentation.step_spells =
        [(1, vec![116]), (2, vec![133, 116])].into();
    env.exec(
        r#"
        function CheckSpells(stepID, ...)
            local count, spells = select(8, C_Scenario.GetStepInfo(stepID))
            assert(count == select('#', ...) and #spells == count, count)
            for index = 1, count do
                local spellID = select(index, ...)
                assert(spells[index].spellID == spellID)
                assert(spells[index].name == C_Spell.GetSpellName(spellID))
                assert(type(spells[index].icon) == "number")
            end
        end
        CheckSpells(nil, 133, 116)
        CheckSpells(1, 133, 116)
        SetStep(1, 48)
        CheckSpells(2, 116)
        A_Admin.ClearChallengeRun()
        assert(select(9, C_Scenario.GetStepInfo()) == nil)
        "#,
    )
    .unwrap();
}

#[test]
fn a_step_argument_that_is_not_a_number_is_ignored() {
    let env = scenario_env();
    env.exec(
        r#"
        SetStep(1, 48) SetStep(2, 48)
        for _, argument in ipairs({ "1", {}, true }) do
            assert(C_Scenario.GetStepInfo(argument) == "Step 2")
        end
        assert(C_Scenario.GetStepInfo(1) == "Step 1")
        "#,
    )
    .unwrap();
}

fn scenario_events(env: &WowLuaEnv) -> Vec<String> {
    let mut events = event_log::take(env);
    events.retain(|event| event.starts_with("SCENARIO_"));
    events
}

#[test]
fn a_state_message_tells_whether_the_step_changed() {
    let env = scenario_env();
    event_log::install(&env);
    for (script, expected) in [
        ("SetStep(1, 48)", "SCENARIO_UPDATE|true"),
        ("SetStep(1, 48, true)", "SCENARIO_UPDATE|false"),
        ("SetStep(2, 48)", "SCENARIO_UPDATE|true"),
        ("A_Admin.ClearChallengeRun()", "SCENARIO_UPDATE|nil"),
    ] {
        env.exec(script).unwrap();
        let events = scenario_events(&env);
        let updates: Vec<_> = events
            .iter()
            .filter(|event| event.starts_with("SCENARIO_UPDATE"))
            .collect();
        assert_eq!(updates, [expected], "{script}");
    }
    env.exec("A_Admin.ClearChallengeRun()").unwrap();
    assert_eq!(scenario_events(&env), Vec::<String>::new());
}

#[test]
fn a_new_scenario_shows_the_criteria_again() {
    const SHOW_EVENT: &str = "SCENARIO_CRITERIA_SHOW_STATE_UPDATE|true";
    let env = scenario_env();
    env.exec("SetStep(1, 48) A_Admin.SetScenarioCriteriaShown(false)")
        .unwrap();
    event_log::install(&env);
    env.exec("SetStep(2, 48) assert(C_Scenario.ShouldShowCriteria() == false)")
        .unwrap();
    assert!(
        !scenario_events(&env)
            .iter()
            .any(|event| event == SHOW_EVENT)
    );
    env.exec("SetStep(1, 49) assert(C_Scenario.ShouldShowCriteria() == true)")
        .unwrap();
    assert!(
        scenario_events(&env)
            .iter()
            .any(|event| event == SHOW_EVENT)
    );
}

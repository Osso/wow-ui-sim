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
                assert(spells[index].spellName == C_Spell.GetSpellName(spellID))
                assert(type(spells[index].spellIcon) == "number")
                assert(spells[index].name == nil and spells[index].icon == nil)
                local row = C_ScenarioInfo.GetScenarioStepInfo(stepID).spells[index]
                assert(row.spellID == spellID and row.name == spells[index].spellName)
                assert(row.icon == spells[index].spellIcon and row.spellName == nil)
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

/// A paladin has no Frostbolt and no Fireball.
#[test]
fn cast_spell_by_id_accepts_the_spells_of_the_current_step() {
    let env = scenario_env();
    env.exec(
        r#"
        function SetSpells(stepID, ...)
            A_Admin.SetScenarioCriteria(
                { stepID = stepID, title = "", description = "", scenarioID = 48, spells = { ... } }, {})
        end
        function CheckCast(spellID, expected)
            A_Admin.SetGCD(0)
            CastSpellByID(spellID)
            assert(UnitCastingInfo("player") == expected, tostring(UnitCastingInfo("player")))
            SpellStopCasting()
        end
        A_Admin.SetPlayerPower(100000, 100000, 0)
        A_Admin.SetTarget("Boss", 63, 1, true)
        CheckCast(116, nil)
        SetSpells(1, 116)
        CheckCast(116, "Frostbolt")
        CheckCast(133, nil)
        assert(not C_SpellBook.IsSpellKnown(116), "not known")
        SetSpells(2, 133)
        CheckCast(116, nil)
        CheckCast(133, "Fireball")
        A_Admin.ClearChallengeRun()
        CheckCast(133, nil)
        "#,
    )
    .unwrap();
}

#[test]
fn a_step_argument_follows_the_number_rule_of_lua() {
    let env = scenario_env();
    env.exec(
        r#"
        SetStep(1, 48) SetStep(2, 48)
        for _, argument in ipairs({ "", "abc", {}, true }) do
            assert(C_Scenario.GetStepInfo(argument) == "Step 2")
            local ok, message = pcall(C_Scenario.GetBonusStepRewardQuestID, argument)
            assert(not ok and message:find("Usage: C_Scenario.GetBonusStepRewardQuestID", 1, true))
        end
        assert(not pcall(C_Scenario.GetBonusStepRewardQuestID))
        for _, argument in ipairs({ 1, "1", "1 ", "0x1", 1.7, "1.7" }) do
            assert(C_Scenario.GetStepInfo(argument) == "Step 1", argument)
            assert(C_Scenario.GetBonusStepRewardQuestID(argument) == 0)
        end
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

/// Clean room answer 349, part 5: the order of one full state message.
#[test]
fn a_state_message_has_the_native_event_order() {
    const MESSAGE: &str = r#"
        A_Admin.SetScenarioCriteria(
            { stepID = 2, title = "Step 2", description = "", scenarioID = 49 },
            {{ criteriaID = 21, description = "A", quantityString = "0" },
             { criteriaID = 20, description = "B", quantityString = "0" }})
    "#;
    let env = scenario_env();
    env.exec("SetStep(1, 48) A_Admin.SetScenarioCriteriaShown(false)")
        .unwrap();
    env.exec(
        r#"
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("SCENARIO_CRITERIA_UPDATE")
        frame:SetScript("OnEvent", function()
            SeenStep = SeenStep or C_Scenario.GetStepInfo()
            SeenShown = C_Scenario.ShouldShowCriteria()
        end)
        "#,
    )
    .unwrap();
    event_log::install(&env);
    env.exec(MESSAGE).unwrap();
    let mut expected = vec![
        "SCENARIO_CRITERIA_UPDATE|21",
        "SCENARIO_CRITERIA_UPDATE|20",
        "SCENARIO_UPDATE|true",
        "SCENARIO_CRITERIA_SHOW_STATE_UPDATE|true",
    ];
    assert_eq!(scenario_events(&env), expected);
    env.exec("assert(SeenStep == 'Step 2' and SeenShown == true)")
        .unwrap();

    // The same data again: each criterion has its event, and the flag has no change.
    env.exec(MESSAGE).unwrap();
    expected.truncate(2);
    expected.push("SCENARIO_UPDATE|false");
    assert_eq!(scenario_events(&env), expected);
}

#[test]
fn the_criteria_flag_has_an_event_only_on_a_change() {
    let env = scenario_env();
    env.exec("SetStep(1, 48)").unwrap();
    event_log::install(&env);
    for (script, expected, flag) in [
        ("A_Admin.SetScenarioCriteriaShown(true)", None, true),
        (
            "A_Admin.SetScenarioCriteriaShown(false)",
            Some("false"),
            false,
        ),
        ("A_Admin.SetScenarioCriteriaShown(false)", None, false),
        ("SetStep(2, 48)", None, false),
        ("SetStep(1, 49)", Some("true"), true),
        ("SetStep(1, 50)", None, true),
    ] {
        env.exec(script).unwrap();
        let events = scenario_events(&env);
        let shown = events
            .iter()
            .find_map(|event| event.strip_prefix("SCENARIO_CRITERIA_SHOW_STATE_UPDATE|"));
        assert_eq!(shown, expected, "{script}");
        let stored: bool = env.eval("return C_Scenario.ShouldShowCriteria()").unwrap();
        assert_eq!(stored, flag, "{script}");
    }
}

/// Clean room answers 349, part 2, and 350, part 11: the argument is ignored.
#[test]
fn the_scenario_record_has_the_stage_of_get_info() {
    let env = scenario_env();
    env.exec(
        r#"
        function CheckRecord(stage, stages, complete)
            local info = C_ScenarioInfo.GetScenarioInfo(702)
            assert(info.currentStage == stage, info.currentStage)
            assert(info.numStages == stages, info.numStages)
            assert(info.isComplete == complete)
        end
        assert(select('#', C_ScenarioInfo.GetScenarioInfo()) == 0)
        SetStep(702, 48) SetStep(705, 48)
        CheckRecord(2, 2, false)
        "#,
    )
    .unwrap();
    for step in &mut env.state().borrow_mut().scenario.steps {
        step.completed = true;
    }
    env.exec("CheckRecord(2, 0, true)").unwrap();
    env.exec(
        "assert(select(2, C_Scenario.GetInfo()) == 2 and select(3, C_Scenario.GetInfo()) == 0)",
    )
    .unwrap();
    env.state().borrow_mut().scenario.current_step = 999;
    env.exec("CheckRecord(0, 0, true)").unwrap();
}

/// Clean room answer 350, part 11.
#[test]
fn a_bonus_step_without_a_server_entry_is_shown_by_get_step_info_only() {
    let env = scenario_env();
    env.exec("SetStep(1, 48)").unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.scenario.steps.extend([4, 5, 6].map(bonus_step));
        sim.scenario_presentation.shown_bonus_steps = [(1, true), (5, true), (6, false)].into();
    }
    env.exec(
        r#"
        for stepID, expected in pairs({
            [1] = { false, false }, [4] = { true, false }, [5] = { true, true }, [6] = { false, false },
        }) do
            local record = C_ScenarioInfo.GetScenarioStepInfo(stepID)
            assert(select(7, C_Scenario.GetStepInfo(stepID)) == expected[1], stepID)
            assert(record.shouldShowBonusObjective == expected[2], stepID)
        end
        "#,
    )
    .unwrap();
}

#[test]
fn the_step_record_reads_a_signed_step_id() {
    let env = scenario_env();
    env.exec(
        r#"
        SetStep(1, 48) SetStep(2, 48)
        local query = C_ScenarioInfo.GetScenarioStepInfo
        assert(query().stepID == 2 and query(nil).stepID == 2 and query("1.7").stepID == 1)
        assert(query().rewardQuestID == 0)
        assert(select('#', query(999)) == 0 and select('#', query(-1)) == 0)
        assert(select(11, C_Scenario.GetStepInfo(999)) == nil)
        for _, value in ipairs({ {}, "abc", true, 2147483648 }) do
            local ok, message = pcall(query, value)
            assert(not ok and message == "bad argument #1 to 'GetScenarioStepInfo' ("
                .. "outside of expected range -2147483648 to 2147483647 - Usage: local scenarioStepInfo"
                .. " = C_ScenarioInfo.GetScenarioStepInfo([scenarioStepID]))", message)
        end
        "#,
    )
    .unwrap();
}

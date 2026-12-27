#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::{WowLuaEnv, state::ScenarioStep};

fn bonus_step(id: i32, reward: Option<i32>) -> ScenarioStep {
    ScenarioStep {
        step_id: id,
        title: format!("Bonus {id}"),
        description: String::new(),
        num_criteria: 1,
        completed: false,
        is_bonus_step: true,
        bonus_reward_quest_id: reward,
    }
}

fn load_bonus_tracker() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::settle_headless_startup(&env);
    env.exec("A_Admin.SetScenarioCriteria({stepID=1,title='Main',description='Details'}, {})")
        .unwrap();
    env.state()
        .borrow_mut()
        .scenario
        .steps
        .extend([bonus_step(4, Some(35001)), bonus_step(9, None)]);
    env
}

#[test]
fn forever_bonus_tracker_skips_unrewarded_steps() {
    let env = load_bonus_tracker();
    env.exec(
        r#"
        local steps = C_Scenario.GetBonusSteps()
        assert(#steps == 2 and steps[1] == 4 and steps[2] == 9)
        assert(C_Scenario.GetBonusStepRewardQuestID(4) == 35001)
        assert(C_Scenario.GetBonusStepRewardQuestID(9) == 0)
    "#,
    )
    .unwrap();
    check_reward_tooltip_reuse(&env);
    env.exec("A_Admin.ClearChallengeRun(); assert(#C_Scenario.GetBonusSteps() == 0)")
        .unwrap();
}

fn check_reward_tooltip_reuse(env: &WowLuaEnv) {
    env.exec(
        r#"
        assert(not HaveQuestRewardData(35001))
        local block = CreateFrame('Frame', nil, UIParent, 'BonusObjectiveTrackerBlockTemplate')
        block.parentModule = BonusObjectiveTracker
        block:Show()
        GameTooltip:Hide()
        for _, id in ipairs({-4, -9, -4}) do
            block.id = id
            block:OnEnter()
            if id == -4 then
                assert(GameTooltip:IsShown() and block.hasRewardsTooltip)
                assert(GameTooltip:GetOwner() == block and GameTooltip.waitingForData)
                assert(GameTooltipTextLeft1:GetText() == RETRIEVING_DATA)
            else
                assert(not GameTooltip:IsShown() and not block.hasRewardsTooltip)
            end
            block:OnLeave()
            assert(not GameTooltip:IsShown() and block.hasRewardsTooltip == nil)
        end
    "#,
    )
    .unwrap();
}

#[test]
fn forever_completion_classification_reads_supplied_state() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().scenario.in_scenario = true;
    // Type 3 of the Scenario table is a dungeon.
    for (scenario_type, dungeon) in [(0, false), (3, true), (1, false)] {
        env.state().borrow_mut().scenario.scenario_type = scenario_type;
        assert_eq!(
            env.eval::<bool>("return C_Scenario.TreatScenarioAsDungeon()")
                .unwrap(),
            dungeon
        );
    }
}

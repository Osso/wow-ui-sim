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
        local block = CreateFrame('Frame')
        block.id = -9
        GameTooltip:Hide()
        BonusObjectiveBlockMixin.TryShowRewardsTooltip(block)
        assert(not GameTooltip:IsShown() and not block.hasRewardsTooltip)
        A_Admin.ClearChallengeRun()
        assert(#C_Scenario.GetBonusSteps() == 0)
    "#,
    )
    .unwrap();
}

#[test]
fn forever_completion_classification_reads_supplied_state() {
    let env = WowLuaEnv::new().unwrap();
    for dungeon in [false, true, false] {
        env.state()
            .borrow_mut()
            .scenario_presentation
            .treat_as_dungeon = dungeon;
        assert_eq!(
            env.eval::<bool>("return C_Scenario.TreatScenarioAsDungeon()")
                .unwrap(),
            dungeon
        );
    }
}

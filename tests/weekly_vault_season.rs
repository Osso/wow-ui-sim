#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn vault_period_tiers_examples_and_encounters_follow_season_catalog() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(VAULT_PERIOD_TIERS_EXAMPLES_AND_ENCOUNTERS_FOLLOW_SEASON_CATALOG_LUA)
        .unwrap();
}

#[test]
fn original_weekly_reward_util_uses_run_counts_and_panel_uses_vault_access() {
    let env = crate::common::panel_fixtures::setup_env();
    let ui = crate::common::blizzard_ui_dir();
    for addon in ["Blizzard_WeeklyRewardsUtil", "Blizzard_WeeklyRewards"] {
        let toc = wow_ui_sim::loader::find_toc_file(&ui.join(addon)).unwrap();
        if !env
            .eval::<bool>(&format!("return C_AddOns.IsAddOnLoaded('{addon}')"))
            .unwrap()
        {
            wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
        }
    }
    env.exec(r#"
        local vault = C_WeeklyRewards
        A_Admin.SetVaultSeason('{"vaultAccess":true,"dungeonRuns":{"heroic":3,"mythic":1,"mythicPlus":0}}')
        local level, count = WeeklyRewardsUtil.GetLowestLevelInTopDungeonRuns(4)
        assert(level == WeeklyRewardsUtil.HeroicLevel and count == 3)
        ShowUIPanel(WeeklyRewardsFrame)
        assert(WeeklyRewardsFrame:IsShown() and vault.HasInteraction())
        HideUIPanel(WeeklyRewardsFrame)
        assert(not vault.HasInteraction())
        A_Admin.SetVaultSeason('{"vaultAccess":false,"dungeonRuns":{"heroic":0,"mythic":4,"mythicPlus":0}}')
        level, count = WeeklyRewardsUtil.GetLowestLevelInTopDungeonRuns(4)
        assert(level == WeeklyRewardsUtil.MythicLevel and count == 4)
        ShowUIPanel(WeeklyRewardsFrame)
        assert(WeeklyRewardsFrame:IsShown() and not vault.HasInteraction())
        HideUIPanel(WeeklyRewardsFrame)
    "#).unwrap();
}

#[test]
fn weekly_reward_hyperlinks_share_cached_reward_identity_and_readiness() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local first = 'item:1728:0:0:0:0:0:0:0:0:0:0:0:1:591:0:0:0:0::0'
        local second = '|cnIQ1:|Hitem:127830:0:0:0:0:0:0:0:0:0:0:0:0:0:0:0:0::0|h[Reward]|h|r'
        A_Admin.SetWeeklyRewardEntry(102, first)
        A_Admin.SetWeeklyRewardEntry('0x0020000000000000', second)
        assert(C_WeeklyRewards.GetItemHyperlink(102) == nil)
        A_Admin.SetWeeklyRewardsReady(true)
        assert(C_WeeklyRewards.GetItemHyperlink(102):find('|H'..first..'|h', 1, true))
        assert(C_WeeklyRewards.GetItemHyperlink('0x0020000000000000') == second)
        A_Admin.ClearWeeklyRewards()
        assert(C_WeeklyRewards.GetItemHyperlink(102) == nil)
        assert(C_WeeklyRewards.GetItemHyperlink('0x0020000000000000') == nil)
    "#,
    )
    .unwrap();
}

const VAULT_PERIOD_TIERS_EXAMPLES_AND_ENCOUNTERS_FOLLOW_SEASON_CATALOG_LUA: &str = r#"
        local vault = C_WeeklyRewards
        A_Admin.SetVaultSeason([[{
            "currentPeriod":25,"rewardPeriod":24,"retirement":"warning",
            "tiers":[{"id":101,"difficultyId":2,"levels":[{"level":0,"itemLevel":600}]},
                     {"id":102,"difficultyId":23,"levels":[{"level":0,"itemLevel":610},{"level":2,"itemLevel":616}]}],
            "encounters":[{"activityType":3,"index":1,"encounters":[{"encounterId":44,"bestDifficulty":2,"uiOrder":1,"instanceId":20}]},
                          {"activityType":3,"index":2,"encounters":[{"encounterId":45,"bestDifficulty":23,"uiOrder":2,"instanceId":21}]}],
            "examples":[{"id":101,"hyperlink":"item:6948","upgradeHyperlink":"item:117"},
                        {"id":102,"hyperlink":"item:117","upgradeHyperlink":"item:6948"}]
        }]])
        assert(not vault.AreRewardsForCurrentRewardPeriod())
        assert(vault.ShouldShowRetirementMessage() and not vault.ShouldShowFinalRetirementMessage())
        assert(vault.GetDifficultyIDForActivityTier(101) == 2)
        assert(vault.GetDifficultyIDForActivityTier(102) == 23)
        local ok,id,level,ilvl = vault.GetNextActivitiesIncrease(101, 0)
        assert(ok and id == 102 and level == 0 and ilvl == 610)
        ok,id,level,ilvl = vault.GetNextActivitiesIncrease(102, 0)
        assert(ok and id == 102 and level == 2 and ilvl == 616)
        assert(vault.GetNextActivitiesIncrease(102, 2))
        assert(select(2,vault.GetNextActivitiesIncrease(102,2)) == nil)
        local one = vault.GetActivityEncounterInfo(3,1)[1]
        local two = vault.GetActivityEncounterInfo(3,2)[1]
        assert(one.encounterID == 44 and one.bestDifficulty == 2 and one.instanceID == 20)
        assert(two.encounterID == 45 and two.bestDifficulty == 23 and two.uiOrder == 2)
        local first,up = vault.GetExampleRewardItemHyperlinks(101)
        assert(first == 'item:6948' and up == 'item:117')
        first,up = vault.GetExampleRewardItemHyperlinks(102)
        assert(first == 'item:117' and up == 'item:6948')
        A_Admin.SetVaultSeason('{"currentPeriod":25,"rewardPeriod":25,"retirement":"finalWeek"}')
        assert(vault.AreRewardsForCurrentRewardPeriod())
        assert(not vault.ShouldShowRetirementMessage() and vault.ShouldShowFinalRetirementMessage())
        assert(vault.GetDifficultyIDForActivityTier(101) == nil)
        assert(vault.GetActivityEncounterInfo(3,2) == nil)
    "#;

#[cfg(feature = "client-retail")]
#[test]
fn weekly_rewards_original_tutorial_handles_supplied_activity_rewards() {
    use wow_ui_sim::lua_api::state::GreatVaultActivityReward;
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_WeeklyRewards"],
        &[],
        |env, _| {
            env.exec("A_Admin.SetVaultActivity(Enum.WeeklyRewardChestThresholdType.Activities, 1, 1, 1, 2)").unwrap();
            let item_type: i32 = env.eval("return Enum.CachedRewardType.Item").unwrap();
            for (item, quantity) in [(6948, 2), (2852, 3)] {
                env.state().borrow_mut().world.great_vault_activities[0].rewards =
                    vec![GreatVaultActivityReward {
                        reward_type: item_type,
                        id: item,
                        quantity,
                        item_db_id: None,
                    }];
                env.exec("WeeklyRewardsFrame:TryDisplayingClassSetTutorial()")
                    .unwrap();
                let (actual_item, actual_quantity): (i32,i32) = env.eval("local reward=C_WeeklyRewards.GetActivities()[1].rewards[1]; return reward.id,reward.quantity").unwrap();
                assert_eq!((actual_item, actual_quantity), (item, quantity));
            }
        },
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn weekly_rewards_original_dungeon_threshold_uses_english_plural() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_WeeklyRewards"], &[], |env, _| {
            for (threshold, noun) in [(1, "Dungeon"), (4, "Dungeons")] {
                env.exec(&format!("A_Admin.SetVaultActivity(Enum.WeeklyRewardChestThresholdType.Activities, 1, 0, {threshold}, 2)")).unwrap();
                let text: String = env.eval(r#"
                    local activity = CreateFrame('Frame', nil, UIParent, 'WeeklyRewardActivityTemplate')
                    activity:Refresh(C_WeeklyRewards.GetActivities(Enum.WeeklyRewardChestThresholdType.Activities)[1])
                    return activity.Threshold:GetText()
                "#).unwrap();
                assert_eq!(wow_ui_sim::render::strip_wow_markup(&text), format!("Complete {threshold} Heroic, Mythic, or Timewalking {noun}"));
            }
        },
    );
}

#![cfg(feature = "client-retail")]

#[test]
fn original_mission_tooltip_uses_mission_identity_capacity_and_rewards() {
    use crate::common::blizzard_addon_harness::{load_blizzard_addon_closure_into_env, new_blizzard_addon_env};
    let cache = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let env = new_blizzard_addon_env(&cache);
    crate::common::load_game_startup_inventory(&env);
    load_blizzard_addon_closure_into_env(&env, &cache, &["Blizzard_GarrisonBase"], &[]);
    env.exec(MISSIONS).unwrap();
}

const MISSIONS: &str = r#"
assert(C_AddOns.IsAddOnLoaded('Blizzard_GarrisonBase'))
local land = Enum.GarrisonFollowerType.FollowerType_6_0_GarrisonFollower
local boat = Enum.GarrisonFollowerType.FollowerType_6_0_Boat
local function mission(id, db, name, followerType, maxFollowers, title)
    return {missionID=id, missionDBID=db, name=name, followerTypeID=followerType, maxFollowers=maxFollowers,
            level=1, durationSeconds=60, duration='1 minute', timeLeft='', xp=0,
            canBeCompleted=false, rewards={{title=title}}, inProgress=false, completed=false}
end
A_Admin.SetGarrisonMissions({mission(901, 501, 'Land survey', land, 3, 'Survey reward'),
                             mission(902, 502, 'Sea patrol', boat, 2, 'Patrol reward')})
local tooltip = FloatingGarrisonMissionTooltip
FloatingGarrisonMission_Show(901, 501)
assert(tooltip.Name:GetText() == 'Land survey')
assert(tooltip.FollowerRequirement:GetText() == GARRISON_MISSION_TOOLTIP_NUM_REQUIRED_FOLLOWERS:format(3,1,1,1))
assert(tooltip.Rewards:GetText() == 'Survey reward')
FloatingGarrisonMission_Show(902, 502)
assert(tooltip.Name:GetText() == 'Sea patrol')
assert(tooltip.FollowerRequirement:GetText() == GARRISON_SHIPYARD_MISSION_TOOLTIP_NUM_REQUIRED_FOLLOWERS:format(2,1,1,1))
assert(tooltip.Rewards:GetText() == 'Patrol reward')
assert(C_Garrison.GetMissionRewardInfo(902, 501) == nil)
assert(C_Garrison.GetMissionName(903) == nil)
"#;

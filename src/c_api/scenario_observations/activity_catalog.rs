pub(super) use sim_quests::c_api::scenario_observations::activity_catalog::register;
pub(super) use sim_quests::c_api::scenario_observations::activity_catalog::supply;
#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[cfg(not(classic_client_api))]
    #[test]
    fn reward_catalog_projects_distinct_difficulties() {
        WowLuaEnv::new().unwrap().exec(r#"
            A_Admin.SetActivityCatalog('{"mythicRewardLevels":{"2":{"weekly":250,"endOfRun":240},"8":{"weekly":270,"endOfRun":263}},"mythicRewardIncreases":{"2":{"nextLevel":4,"itemLevel":250},"8":{}}}')
            local weekly, run = C_MythicPlus.GetRewardLevelForDifficultyLevel(2)
            assert(weekly == 250 and run == 240)
            weekly, run = C_MythicPlus.GetRewardLevelForDifficultyLevel(8)
            assert(weekly == 270 and run == 263)
            local data, level, item = C_WeeklyRewards.GetNextMythicPlusIncrease(2)
            assert(data and level == 4 and item == 250)
            data, level, item = C_WeeklyRewards.GetNextMythicPlusIncrease(8)
            assert(data and level == nil and item == nil)
            A_Admin.SetActivityCatalog('{}')
            weekly, run = C_MythicPlus.GetRewardLevelForDifficultyLevel(2)
            assert(weekly == 0 and run == 0)
            data, level, item = C_WeeklyRewards.GetNextMythicPlusIncrease(2)
            assert(data == false and level == nil and item == nil)
        "#).unwrap();
    }

    #[test]
    fn instance_catalog_preserves_level_kind_and_order() {
        WowLuaEnv::new().unwrap().exec(r#"
            A_Admin.SetActivityCatalog('{"levelUpDungeons":{"20":[12,16],"25":[28]},"levelUpRaids":{"20":[40]},"unlockedDungeons":{"20":[16],"25":[28]},"unlockedRaids":{"20":[50,60]},"jailersTowerTypeNames":{"1":"First Tower","2":"Second Tower"}}')
            assert(C_ScenarioInfo.GetJailersTowerTypeString(1) == "First Tower")
            assert(C_ScenarioInfo.GetJailersTowerTypeString(2) == "Second Tower")
            assert(table.concat(C_LFGInfo.GetLevelUpInstances(20, false), ',') == '12,16')
            assert(table.concat(C_LFGInfo.GetLevelUpInstances(20, true), ',') == '40')
            assert(table.concat(C_LFGInfo.GetLevelUpInstances(25, false), ',') == '28')
            assert(table.concat(C_PlayerInfo.GetInstancesUnlockedAtLevel(20, false), ',') == '16')
            assert(table.concat(C_PlayerInfo.GetInstancesUnlockedAtLevel(25, false), ',') == '28')
            assert(table.concat(C_PlayerInfo.GetInstancesUnlockedAtLevel(20, true), ',') == '50,60')
            A_Admin.SetActivityCatalog('{}')
            assert(C_ScenarioInfo.GetJailersTowerTypeString(1) == nil)
            assert(#C_LFGInfo.GetLevelUpInstances(20, false) == 0)
            assert(select('#', C_PlayerInfo.GetInstancesUnlockedAtLevel(20, false)) == 0)
        "#).unwrap();
    }
}

#[cfg(test)]
#[test]
fn auction_cancellation_permission_follows_existing_owned_rows() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        A_Admin.ClearOwnedAuctions()
        A_Admin.AddOwnedAuction(101,501,70,3,90,150,0,2,200)
        A_Admin.AddOwnedAuction(102,502,80,4,80,180,0,3,300)
        A_Admin.SetActivityCatalog('{"cancelableAuctionIds":[101,999]}')
        assert(C_AuctionHouse.CanCancelAuction(101) and not C_AuctionHouse.CanCancelAuction(102))
        assert(not C_AuctionHouse.CanCancelAuction(999))
        A_Admin.SetActivityCatalog('{"cancelableAuctionIds":[102]}')
        assert(not C_AuctionHouse.CanCancelAuction(101) and C_AuctionHouse.CanCancelAuction(102))
        A_Admin.ClearOwnedAuctions()
        assert(not C_AuctionHouse.CanCancelAuction(102))
    "#,
        )
        .unwrap();
}

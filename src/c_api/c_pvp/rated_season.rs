#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
const SEASON: &str = r#"{
  "displaySeason": 3, "soloShuffleMinItemLevel": 610, "soloRbgMinItemLevel": 620,
  "rewardAchievementId": 12345, "bestTierId": 51,
  "tiers": {
    "51":{"bracket":1,"name":"Tier A","descendRating":100,"ascendRating":200,"descendTier":0,"ascendTier":52,"pvpTierEnum":3,"tierIconId":131},
    "52":{"bracket":1,"name":"Tier B","descendRating":200,"ascendRating":300,"descendTier":51,"ascendTier":0,"pvpTierEnum":4,"tierIconId":132},
    "61":{"bracket":2,"name":"Other bracket","descendRating":120,"ascendRating":220,"descendTier":0,"ascendTier":0,"pvpTierEnum":3,"tierIconId":133}
  },
  "rewardLevels":{"3":{"activityItemLevel":610,"weeklyItemLevel":619},"4":{"activityItemLevel":620,"weeklyItemLevel":629}}
}"#;

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn rated_season_rank_and_level_queries_follow_catalog() {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.exec(&format!("A_Admin.SetRatedPvpSeason([[{SEASON}]])"))
        .unwrap();
    env.exec(r#"
        assert(C_PvP.GetUIDisplaySeason() == 3)
        assert(C_PvP.GetRatedSoloShuffleMinItemLevel() == 610)
        assert(C_PvP.GetRatedSoloRBGMinItemLevel() == 620)
        assert(C_PvP.GetPVPSeasonRewardAchievementID() == 12345)
        local best, next = C_PvP.GetSeasonBestInfo(); assert(best == 51 and next == 52)
        assert(C_PvP.GetPvpTierID(3, 1) == 51 and C_PvP.GetPvpTierID(3, 2) == 61)
        assert(C_PvP.GetPvpTierID(4, 1) == 52 and C_PvP.GetPvpTierID(4, 2) == nil)
        local a,b = C_PvP.GetPvpTierInfo(51), C_PvP.GetPvpTierInfo(52)
        assert(a.name == 'Tier A' and a.descendRating == 100 and a.ascendRating == 200 and a.descendTier == 0 and a.ascendTier == 52 and a.pvpTierEnum == 3 and a.tierIconID == 131)
        assert(b.name == 'Tier B' and b.descendRating == 200 and b.ascendRating == 300 and b.descendTier == 51 and b.ascendTier == 0 and b.pvpTierEnum == 4 and b.tierIconID == 132)
        assert(C_PvP.GetPvpTierInfo(99) == nil)
        local a,b = C_PvP.GetRewardItemLevelsByTierEnum(3); assert(a == 610 and b == 619)
        local a,b = C_PvP.GetRewardItemLevelsByTierEnum(4); assert(a == 620 and b == 629)
    "#).unwrap();
    assert_new_season(&env);
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
fn assert_new_season(env: &crate::lua_api::WowLuaEnv) {
    env.exec(r#"
        A_Admin.SetRatedPvpSeason([[{"displaySeason":4,"soloShuffleMinItemLevel":710,"soloRbgMinItemLevel":720,"rewardAchievementId":54321,"bestTierId":52,"tiers":{"52":{"bracket":1,"name":"Tier B","descendRating":200,"ascendRating":300,"descendTier":0,"ascendTier":0,"pvpTierEnum":4,"tierIconId":132}}}]])
        assert(C_PvP.GetUIDisplaySeason() == 4)
        assert(C_PvP.GetRatedSoloShuffleMinItemLevel() == 710)
        assert(C_PvP.GetRatedSoloRBGMinItemLevel() == 720)
        assert(C_PvP.GetPVPSeasonRewardAchievementID() == 54321)
        local best,next = C_PvP.GetSeasonBestInfo(); assert(best == 52 and next == nil)
        assert(C_PvP.GetPvpTierInfo(51) == nil)
    "#).unwrap();
}

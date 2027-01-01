#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn rated_and_brawl_rewards_follow_separate_offers() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetRatedPvpRewards([[{"ratedBg":{"reward":{"honor":15,"experience":5}},"soloShuffle":{"reward":{"honor":22}},"soloRbg":{"reward":{"honor":33}},"brawls":{"1":{"offer":{"reward":{"honor":44,"currencies":[{"id":1602,"quantity":9}]}},"hasWon":true},"2":{"offer":{"reward":{"honor":55,"items":[{"id":450,"name":"Reward","texture":132000,"quantity":2}]},"roleShortage":{"validRoles":["HEALER"],"rewardSpellID":123,"rewardItemID":450}},"hasWon":false}}}]])
        local h,x = C_PvP.GetRatedBGRewards(); assert(h == 15 and x == 5)
        assert(C_PvP.GetRatedSoloShuffleRewards() == 22)
        assert(C_PvP.GetRatedSoloRBGRewards() == 33)
        local h,_,_,c,s,w = C_PvP.GetBrawlRewards(Enum.BrawlType.Battleground)
        assert(h == 44 and c[1].id == 1602 and c[1].quantity == 9 and not s and w)
        local h,_,i,_,s,w = C_PvP.GetBrawlRewards(Enum.BrawlType.Arena)
        assert(h == 55 and i[1].id == 450 and i[1].quantity == 2 and not w)
        assert(s.validRoles[1] == "HEALER" and s.rewardSpellID == 123 and s.rewardItemID == 450)
        assert(select('#', C_PvP.GetBrawlRewards(Enum.BrawlType.LFG)) == 0)
        A_Admin.SetRatedPvpRewards('{"ratedBg":{"reward":{"honor":95}},"soloShuffle":{"reward":{"honor":82}},"soloRbg":{"reward":{"honor":73}}}')
        assert(C_PvP.GetRatedBGRewards() == 95)
        assert(C_PvP.GetRatedSoloShuffleRewards() == 82)
        assert(C_PvP.GetRatedSoloRBGRewards() == 73)
    "#).unwrap();
}

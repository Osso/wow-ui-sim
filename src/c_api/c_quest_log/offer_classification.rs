#[test]
fn quest_offer_classifications_are_independent() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetQuestOfferClassification(990011, '{"questType":1,"trivial":true,"containsFirstTimeRepBonus":true}')
        A_Admin.SetQuestOfferClassification(990012, '{"questType":2,"ignoresAccountCompletedFiltering":true,"displayTimeRemaining":true}')
        assert(C_QuestLog.GetQuestType(990011) == 1 and C_QuestLog.GetQuestType(990012) == 2)
        assert(C_QuestLog.GetQuestType(990013) == nil)
        assert(C_QuestLog.IsQuestTrivial(990011) and not C_QuestLog.IsQuestTrivial(990012))
        assert(not C_QuestLog.QuestIgnoresAccountCompletedFiltering(990011) and C_QuestLog.QuestIgnoresAccountCompletedFiltering(990012))
        assert(C_QuestLog.QuestContainsFirstTimeRepBonusForPlayer(990011) and not C_QuestLog.QuestContainsFirstTimeRepBonusForPlayer(990012))
        assert(not C_QuestLog.ShouldDisplayTimeRemaining(990011) and C_QuestLog.ShouldDisplayTimeRemaining(990012))
    "#).unwrap();
}

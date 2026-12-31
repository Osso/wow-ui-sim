//! The quest dialog, remote quest and tracker item requests that Forever shares with Retail
//! (spec: docs/admin-api/quests.md).
#![cfg(feature = "client-wowforever")]

use crate::common;
use common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::RewardPack;

const OFFERED_QUEST: u32 = 80_002;
const READY_QUEST: u32 = 80_001;

#[test]
fn the_stock_accept_button_adds_the_offered_quest() {
    let env = common::forever_game_env();
    env.exec(
        r#"
        A_Admin.OpenMultiQuestNpc()
        C_GossipInfo.SelectAvailableQuest(80002)
        assert(QuestFrameDetailPanel:IsVisible())
        assert(not QuestFlagsPVP())
        QuestFrameAcceptButton:Enable()
        QuestFrameAcceptButton:Click()
        assert(not QuestFrame:IsShown())
        "#,
    )
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
    assert!(env.state().borrow().quest_log.contains(&OFFERED_QUEST));
}

#[test]
fn the_reward_claim_turns_the_ready_quest_in() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.OpenMultiQuestNpc()
        C_GossipInfo.SelectActiveQuest(80001)
        GetQuestReward()
        "#,
    )
    .unwrap();
    assert!(!env.state().borrow().quest_log.contains(&READY_QUEST));
}

#[test]
fn a_supplied_offer_and_a_ready_quest_open_without_a_quest_giver() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        ShowQuestOffer(999999)
        ShowQuestComplete(999999)
        assert(GetQuestID() == 0)
        UseQuestLogSpecialItem(1)
        assert(IsQuestLogSpecialItemInRange(1) == nil)
        "#,
    )
    .unwrap();
}

#[test]
fn reward_pack_reads_follow_the_supplied_catalog() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        let pack = RewardPack {
            items: vec![1001],
            currencies: vec![(2001, 3)],
            money: 10_000,
            artifact_power: 5,
            title: Some(3001),
        };
        sim.world.reward_packs.insert(1, pack);
        sim.world.reward_titles.insert(3001, "Title".into());
    }
    env.exec(
        r#"
        assert(GetRewardPackItems(1)[1] == 1001)
        local currency = GetRewardPackCurrencies(1)[1]
        assert(currency.currencyType == 2001 and currency.quantity == 3)
        assert(GetRewardPackMoney(1) == 10000 and GetRewardPackArtifactPower(1) == 5)
        assert(GetRewardPackTitleName(GetRewardPackTitle(1)) == 'Title')
        assert(GetRewardPackMoney(2) == nil and GetRewardPackItems(2) == nil)
        "#,
    )
    .unwrap();
}

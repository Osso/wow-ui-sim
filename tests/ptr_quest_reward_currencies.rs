#![cfg(feature = "client-ptr")]

use wow_ui_sim::lua_api::{WowLuaEnv, state::QuestRewardCurrency};

fn supply_reward(env: &WowLuaEnv) {
    env.exec("A_Admin.SetQuestLogEntry(80101, 'Reward', false)")
        .unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.selected_quest_log_id = Some(80101);
        let rows = &mut sim.quest_log_entries.entries;
        let quest = rows.iter_mut().find(|q| q.quest_id == 80101).unwrap();
        quest.currency_rewards = vec![QuestRewardCurrency {
            currency_id: 1166,
            name: "Supplied tokens".into(),
            texture: "Interface\\Icons\\INV_Misc_Coin_01".into(),
            total_reward_amount: 7,
            base_reward_amount: Some(5),
        }];
    }
}

#[test]
fn ptr_map_reward_currency_button_reads_selected_tooltip_source() {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::settle_headless_startup(&env);
    supply_reward(&env);
    env.state()
        .borrow_mut()
        .quest_currency_tooltip_results
        .insert((80101, "reward".into(), 0), (1166, 7));
    check_map_currency_hover(&env);
}

fn check_map_currency_hover(env: &WowLuaEnv) {
    env.exec(
        r#"
        local parent = QuestMapFrame.DetailsFrame.RewardsFrameContainer.RewardsFrame
        QuestInfo_Display(QUEST_TEMPLATE_MAP_REWARDS, parent, nil, nil, true)
        local row = MapQuestInfoRewardsFrame.RewardButtons[1]
        assert(row:IsShown() and row.objectType == 'currency' and row:GetID() == 1)
        assert(row.currencyInfo.currencyID == 1166 and row.Count:GetText() == '7')
        local frame = row:GetParent()
        while frame do frame:SetAlpha(1); frame:Show(); frame = frame:GetParent() end
        row:GetScript('OnEnter')(row)
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(data and data.id == 1166 and data.lines[1].leftText == 'Timewarped Badge')
        assert(GameTooltip:GetOwner() == row and GameTooltip:IsShown())
        row:GetScript('OnLeave')(row)
        assert(not GameTooltip:IsShown())
    "#,
    )
    .unwrap();
}

#[test]
fn ptr_currency_rewards_follow_explicit_or_selected_quest() {
    let env = WowLuaEnv::new().unwrap();
    supply_reward(&env);
    env.exec(
        r#"
        local rewards = C_QuestInfoSystem.GetQuestRewardCurrencies
        assert(rewards(nil)[1].currencyID == 1166 and rewards()[1].totalRewardAmount == 7)
        assert(#rewards(999999) == 0 and not pcall(rewards, {}))
    "#,
    )
    .unwrap();
    env.state().borrow_mut().selected_quest_log_id = None;
    env.exec(
        r#"
        local rewards = C_QuestInfoSystem.GetQuestRewardCurrencies
        assert(select('#', rewards()) == 0 and rewards(80101)[1].baseRewardAmount == 5)
    "#,
    )
    .unwrap();
}

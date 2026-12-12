use super::*;

fn ptr_env() -> Option<WowLuaEnv> {
    (ACTIVE == ClientProfile::Ptr).then(|| {
        let env = WowLuaEnv::new().expect("create PTR Lua environment");
        crate::common::load_game_startup_inventory(&env);
        env.sync_addon_names_to_lua();
        env.apply_post_load_workarounds();
        wow_ui_sim::startup::settle_headless_startup(&env);
        env
    })
}

fn quest_currency_env() -> Option<WowLuaEnv> {
    match ACTIVE {
        ClientProfile::Retail => retail_env(),
        ClientProfile::Ptr => ptr_env(),
        ClientProfile::WowForever => forever_env(),
        _ => None,
    }
}

const QUEST_REWARD_CURRENCY_ID: i32 = if cfg!(feature = "client-wowforever") {
    515
} else {
    2245
};

fn npc_reward_quest(env: &WowLuaEnv) -> i32 {
    use wow_ui_sim::lua_api::state::CurrencyInfo;
    if ACTIVE != ClientProfile::Ptr {
        return env.state().borrow().quest_log_entries.entries[0].quest_id;
    }
    env.exec("A_Admin.SetQuestLogEntry(81234, 'Supplied NPC reward quest', false)")
        .unwrap();
    env.state().borrow_mut().currency_info.insert(
        QUEST_REWARD_CURRENCY_ID,
        CurrencyInfo {
            currency_id: QUEST_REWARD_CURRENCY_ID,
            name: "Supplied quest tokens".to_owned(),
            description: "Supplied NPC quest currency".to_owned(),
            quality: 1,
            ..CurrencyInfo::default()
        },
    );
    81234
}

fn seed_active_quest_currency_reward(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::quest_readiness::QuestDialogPhase;
    let quest_id = npc_reward_quest(env);
    let mut sim = env.state().borrow_mut();
    sim.gossip.active = true;
    let mut active_quest = sim
        .gossip
        .active_quests
        .first()
        .cloned()
        .unwrap_or_default();
    active_quest.quest_id = quest_id as u32;
    sim.gossip.active_quests = vec![active_quest];
    sim.selected_quest_log_id = Some(quest_id as u32);
    sim.quest_log_entries.readiness.dialog = Some((quest_id, QuestDialogPhase::Rewards));
    drop(sim);
    supply_npc_currency(env, quest_id);
}

fn supply_npc_currency(env: &WowLuaEnv, quest_id: i32) {
    use wow_ui_sim::lua_api::state::QuestRewardCurrency;
    let mut sim = env.state().borrow_mut();
    sim.quest_log_entries
        .entries
        .iter_mut()
        .find(|entry| entry.quest_id == quest_id)
        .expect("seeded quest-log entry")
        .currency_rewards
        .push(QuestRewardCurrency {
            currency_id: QUEST_REWARD_CURRENCY_ID,
            name: "Supplied quest tokens".into(),
            texture: "Interface\\Icons\\INV_Misc_Coin_01".into(),
            total_reward_amount: 9,
            base_reward_amount: None,
        });
    sim.quest_currency_tooltip_results.insert(
        (quest_id, "reward".into(), 0),
        (QUEST_REWARD_CURRENCY_ID, 9),
    );
}

#[test]
fn quest_info_currency_reward_shows_supplied_tooltip() {
    let Some(env) = quest_currency_env() else {
        return;
    };
    seed_active_quest_currency_reward(&env);
    env.exec(&format!("FixtureCurrencyID={QUEST_REWARD_CURRENCY_ID}"))
        .unwrap();
    env.exec(
        r#"
        QuestInfoFrame.questLog = false
        QuestInfo_ShowRewards()
        local reward = QuestInfoRewardsFrame.RewardButtons[1]
        assert(reward:IsShown() and reward.objectType == 'currency', 'original quest currency reward button')
        reward:OnEnter()
        local info = GameTooltip:GetPrimaryTooltipInfo()
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(info and info.getterName == 'GetQuestCurrency', 'NPC quest reward must use GetQuestCurrency')
        assert(data and data.type == Enum.TooltipDataType.Currency and data.id == FixtureCurrencyID, 'quest currency tooltip identity')
        assert(data.lines[1].leftText == C_CurrencyInfo.GetCurrencyInfo(FixtureCurrencyID).name, 'quest reward tooltip title')
        "#,
    )
    .unwrap();
}

#[test]
fn quest_currency_without_dialog_context_returns_no_data() {
    let Some(env) = quest_currency_env() else {
        return;
    };
    seed_active_quest_currency_reward(&env);
    {
        let mut sim = env.state().borrow_mut();
        sim.gossip.active = false;
        sim.quest_log_entries.readiness.dialog = None;
    }
    env.exec(
        r#"
        local get = C_TooltipInfo.GetQuestCurrency
        assert(select('#', get('reward', 1)) == 0, 'missing NPC dialog context must return no data')
        "#,
    )
    .unwrap();
}

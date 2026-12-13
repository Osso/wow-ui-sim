//! PTR quest-log currency hover through the original small reward button.
//!
//! VERIFIED (PTR cache): `SmallQuestRewardItemButtonTemplate` binds its
//! scripts to `QuestInfoRewardItemMixin` (`Mainline/QuestInfo.lua:1276`),
//! which returns early when `GetEffectiveAlpha() <= 0` and, with
//! `QuestInfoFrame.questLog` true and `objectType == "currency"`, calls
//! `GameTooltip:SetQuestLogCurrency(self.type, self:GetID())` (line 1293).
//! The getter uses the selected quest when no questID is passed. Host input
//! is only the entry `currency_rewards` records plus
//! `currency_info` / `currency_tooltip_inputs`; the two rows use distinct
//! currency ids, titles, and amounts so each hover must show its own row.
#![cfg(feature = "client-ptr")]

use std::collections::HashMap;

use wow_ui_sim::c_api::c_tooltip_info_currency::CurrencyTooltipInputs;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{CurrencyInfo, QuestRewardCurrency};

const QUEST_ID: i32 = 80_201;
const FIRST_CURRENCY_ID: i32 = 90_101;
const SECOND_CURRENCY_ID: i32 = 90_102;

struct Expected {
    id: u32,
    currency_id: i32,
    amount: &'static str,
    title: &'static str,
    description: &'static str,
}

const FIRST: Expected = Expected {
    id: 1,
    currency_id: FIRST_CURRENCY_ID,
    amount: "9",
    title: "PTR Quest Marks",
    description: "First supplied currency",
};

const SECOND: Expected = Expected {
    id: 2,
    currency_id: SECOND_CURRENCY_ID,
    amount: "99",
    title: "PTR Quest Gems",
    description: "Second supplied currency",
};

fn load_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create PTR Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::settle_headless_startup(&env);
    env
}

fn xp_inputs() -> CurrencyTooltipInputs {
    CurrencyTooltipInputs {
        flags_0: Some(1 << 3),
        flags_1: Some(1 << 1),
        field_11_xp_quest_difficulty: Some(1),
        local_currency_record: Some(true),
        formatted_numbers: HashMap::from([(9, "9".to_owned()), (99, "99".to_owned())]),
        ..CurrencyTooltipInputs::default()
    }
}

fn currency_row(id: i32, name: &str, description: &str) -> CurrencyInfo {
    CurrencyInfo {
        currency_id: id,
        name: name.to_owned(),
        description: description.to_owned(),
        quality: 1,
        ..CurrencyInfo::default()
    }
}

fn supply_currency(env: &WowLuaEnv) {
    {
        let mut sim = env.state().borrow_mut();
        sim.selected_quest_log_id = Some(QUEST_ID as u32);
    }
    env.exec(&format!(
        "A_Admin.SetQuestLogEntry({QUEST_ID}, 'PTR currency hover', false)"
    ))
    .unwrap();
    let mut sim = env.state().borrow_mut();
    let entry = sim
        .quest_log_entries
        .entries
        .iter_mut()
        .find(|entry| entry.quest_id == QUEST_ID)
        .expect("seeded PTR quest entry");
    entry.currency_rewards = vec![
        QuestRewardCurrency {
            currency_id: FIRST_CURRENCY_ID,
            name: FIRST.title.into(),
            texture: "Interface\\Icons\\INV_Misc_Coin_01".into(),
            total_reward_amount: 999,
            base_reward_amount: None,
        },
        QuestRewardCurrency {
            currency_id: SECOND_CURRENCY_ID,
            name: SECOND.title.into(),
            texture: "Interface\\Icons\\INV_Misc_Coin_01".into(),
            total_reward_amount: 9_900,
            base_reward_amount: None,
        },
    ];
    sim.currency_info.insert(
        FIRST_CURRENCY_ID,
        currency_row(FIRST_CURRENCY_ID, FIRST.title, FIRST.description),
    );
    sim.currency_info.insert(
        SECOND_CURRENCY_ID,
        currency_row(SECOND_CURRENCY_ID, SECOND.title, SECOND.description),
    );
    sim.currency_tooltip_inputs
        .insert(FIRST_CURRENCY_ID, xp_inputs());
    sim.currency_tooltip_inputs
        .insert(SECOND_CURRENCY_ID, xp_inputs());
}

fn create_hover_button(env: &WowLuaEnv) {
    env.exec(
        r#"
        local button = CreateFrame('Button', nil, UIParent, 'SmallQuestRewardItemButtonTemplate')
        __ptrCurrencyButton = button
        local source = debug.getinfo(button.OnEnter, 'S').source:gsub('\\', '/')
        assert(source:find('Blizzard_UIPanels_Game/Mainline/QuestInfo.lua', 1, true), source)
        assert(button:GetScript('OnEnter') and button:GetScript('OnLeave'), 'original template scripts must be bound')
        "#,
    )
    .unwrap();
}

fn activate_button(env: &WowLuaEnv, id: u32) {
    env.exec(&format!(
        r#"
        QuestInfoFrame.questLog = true
        local button = __ptrCurrencyButton
        button:SetID({id}); button.type = 'reward'; button.objectType = 'currency'
        button:SetAlpha(1); button:Show()
        local parent = button:GetParent()
        while parent do parent:SetAlpha(1); parent:Show(); parent = parent:GetParent() end
        assert(button:GetEffectiveAlpha() > 0, 'original reward button must be active')
        button:OnEnter()
        "#
    ))
    .unwrap();
}

fn assert_hover(env: &WowLuaEnv, want: Expected) {
    activate_button(env, want.id);
    env.exec(&format!(
        r#"
        local button = __ptrCurrencyButton
        local info = GameTooltip:GetPrimaryTooltipInfo()
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(info and info.getterName == 'GetQuestLogCurrency', 'currency hover must select GetQuestLogCurrency, got ' .. tostring(info and info.getterName))
        assert(data and data.type == Enum.TooltipDataType.Currency, 'quest currency tooltip must be currency')
        assert(data.id == {currency_id}, 'quest currency tooltip must use supplied currency {currency_id}')
        assert(data.lines[1].leftText == '{title}', 'exact supplied title, got ' .. tostring(data.lines[1].leftText))
        assert(data.lines[2].leftText == '{description}', 'exact supplied description')
        assert(data.lines[3].type == 14 and data.lines[3].leftText == XP .. ': {amount}', 'normalized supplied amount, got ' .. tostring(data.lines[3].leftText))
        assert(#data.lines == 3, 'XP row must end the producer')
        assert(GameTooltip:GetOwner() == button, 'tooltip owner must be the hovered button')
        assert(GameTooltip:IsShown(), 'tooltip must show on OnEnter')
        button:OnLeave()
        assert(not GameTooltip:IsShown(), 'tooltip must hide on OnLeave')
        "#,
        currency_id = want.currency_id,
        amount = want.amount,
        title = want.title,
        description = want.description,
    ))
    .unwrap();
}

#[test]
fn ptr_quest_log_currency_hover_shows_distinct_supplied_rows_and_hides_on_leave() {
    let env = load_env();
    supply_currency(&env);
    create_hover_button(&env);
    assert_hover(&env, FIRST);
    assert_hover(&env, SECOND);
    assert_hover(&env, FIRST);
}

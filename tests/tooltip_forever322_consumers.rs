//! Forever tooltip consumers: spellbook pet bank and quest-log currency hovers.
//!
//! The spellbook hover passes its spell bank to `SetSpellBookItem`
//! (`Blizzard_SpellBookItem.lua:489`); the quest-info reward hover calls
//! `SetQuestLogCurrency(self.type, self:GetID())` with no quest ID
//! (`QuestInfo.lua:1293`). Each case uses two distinct supplied inputs
//! so a constant producer fails.

#![cfg(all(
    feature = "optional-tests",
    any(feature = "client-wowforever", feature = "client-retail")
))]

#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{CurrencyInfo, QuestLogEntry, QuestRewardCurrency};

fn full_env() -> WowLuaEnv {
    tooltip_full_env_helpers::load_full_env_without_post_load()
}

fn require_source(env: &WowLuaEnv, call: &str, suffix: &str) {
    env.exec(&format!(
        "local source = debug.getinfo({call}, 'S').source:gsub('\\\\', '/'); \
         assert(source:find('{suffix}', 1, true), 'consumer must come from {suffix}: ' .. source)"
    ))
    .unwrap();
}

fn hover_lines(env: &WowLuaEnv, call: &str) -> Vec<Option<String>> {
    env.exec(&format!(
        "GameTooltip:Hide(); GameTooltip:ClearHandlerInfo(); GameTooltip:ClearLines(); {call}"
    ))
    .unwrap();
    env.eval(
        "local data = GameTooltip:GetPrimaryTooltipData(); \
         if not data then return {} end; \
         local texts = {}; \
         for i, line in ipairs(data.lines or {}) do texts[i] = line.leftText end; \
         return texts",
    )
    .unwrap()
}

#[test]
fn forever_spellbook_pet_bank_publish_no_player_spell() {
    let env = full_env();
    require_source(
        &env,
        "GameTooltip.SetSpellBookItem",
        "TooltipDataHandler.lua",
    );
    let player = hover_lines(
        &env,
        "GameTooltip:SetSpellBookItem(1, Enum.SpellBookSpellBank.Player)",
    );
    assert!(
        !player.is_empty(),
        "player bank slot 1 must publish its spell tooltip"
    );
    let pet = hover_lines(
        &env,
        "GameTooltip:SetSpellBookItem(1, Enum.SpellBookSpellBank.Pet)",
    );
    assert_eq!(
        pet,
        Vec::<Option<String>>::new(),
        "pet bank must not publish the player spell from slot 1"
    );
    let pet_two = hover_lines(
        &env,
        "GameTooltip:SetSpellBookItem(2, Enum.SpellBookSpellBank.Pet)",
    );
    assert_eq!(
        pet_two,
        Vec::<Option<String>>::new(),
        "pet bank slot 2 must not publish the player spell from slot 2"
    );
    let player_two = hover_lines(
        &env,
        "GameTooltip:SetSpellBookItem(2, Enum.SpellBookSpellBank.Player)",
    );
    assert!(
        player_two != player,
        "distinct player slots must publish distinct spells"
    );
}

const QUEST_ID: i32 = 880322;
const FIRST_CURRENCY_ID: i32 = 515;
const SECOND_CURRENCY_ID: i32 = 61;

fn currency_row(id: i32, name: &str) -> CurrencyInfo {
    CurrencyInfo {
        currency_id: id,
        name: name.into(),
        description: format!("{name} description"),
        quality: 1,
        ..CurrencyInfo::default()
    }
}

fn reward_currency(id: i32, name: &str, amount: i32) -> QuestRewardCurrency {
    QuestRewardCurrency {
        currency_id: id,
        name: name.into(),
        texture: "Interface/Icons/INV_Misc_Coin_01".into(),
        total_reward_amount: amount,
        base_reward_amount: None,
    }
}

fn seed_quest_log_currency(env: &WowLuaEnv) {
    let mut entry = QuestLogEntry::new_supplied(QUEST_ID, "Audit Currency Rewards".into(), false);
    entry.currency_rewards = vec![
        reward_currency(FIRST_CURRENCY_ID, "Honor", 25),
        reward_currency(SECOND_CURRENCY_ID, "Gold", 7),
    ];
    let mut sim = env.state().borrow_mut();
    sim.selected_quest_log_id = Some(QUEST_ID as u32);
    sim.quest_log_entries.entries = vec![entry];
    sim.quest_log_entries.currency_reward_choices.insert(
        (QUEST_ID, 1),
        reward_currency(SECOND_CURRENCY_ID, "Gold", 11),
    );
    sim.currency_info
        .insert(FIRST_CURRENCY_ID, currency_row(FIRST_CURRENCY_ID, "Honor"));
    sim.currency_info
        .insert(SECOND_CURRENCY_ID, currency_row(SECOND_CURRENCY_ID, "Gold"));
}

fn quest_currency_hover(env: &WowLuaEnv, reward_type: &str, index: u32) {
    env.exec(&format!(
        r#"
        QuestInfoFrame.questLog = true
        local button = CreateFrame('Button', nil, UIParent, 'SmallQuestRewardItemButtonTemplate')
        button:SetID({index}); button.type = '{reward_type}'; button.objectType = 'currency'
        button:SetAlpha(1); button:Show()
        local parent = button:GetParent()
        while parent do parent:SetAlpha(1); parent:Show(); parent = parent:GetParent() end
        assert(button:GetEffectiveAlpha() > 0, 'original reward button must be active')
        GameTooltip:Hide(); GameTooltip:ClearHandlerInfo(); GameTooltip:ClearLines()
        button:OnEnter()
        "#
    ))
    .unwrap();
}

fn assert_quest_currency_hover(
    env: &WowLuaEnv,
    reward_type: &str,
    index: u32,
    id: i32,
    title: &str,
) {
    quest_currency_hover(env, reward_type, index);
    env.exec(&format!(
        r#"
        local info = GameTooltip:GetPrimaryTooltipInfo()
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(info and info.getterName == 'GetQuestLogCurrency', 'quest hover must select GetQuestLogCurrency, got ' .. tostring(info and info.getterName))
        assert(data and data.type == Enum.TooltipDataType.Currency, 'quest currency tooltip must be currency')
        assert(data.id == {id}, 'quest currency tooltip must use supplied currency {id}')
        assert(data.lines[1].leftText == '{title}', 'exact supplied title, got ' .. tostring(data.lines[1].leftText))
        assert(GameTooltip:IsShown(), 'tooltip must show on OnEnter')
        "#
    ))
    .unwrap();
}

#[test]
fn forever_quest_log_currency_hover_reads_entry_rewards() {
    let env = full_env();
    require_source(&env, "QuestInfoRewardItemMixin.OnEnter", "QuestInfo.lua");
    seed_quest_log_currency(&env);
    assert_quest_currency_hover(&env, "reward", 1, FIRST_CURRENCY_ID, "Honor");
    assert_quest_currency_hover(&env, "reward", 2, SECOND_CURRENCY_ID, "Gold");
    assert_quest_currency_hover(&env, "choice", 1, SECOND_CURRENCY_ID, "Gold");
}

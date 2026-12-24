//! Item and currency rewards of the original quest frames of Mists, Era and
//! Anniversary, supplied through `A_Admin`.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

const QUEST: u32 = 81_240;
const BREAD: u32 = 4540;
const AMOUNT: i32 = 15;

/// `pane(questLog)` fills the stock reward panel; `hover(objectType)` runs the
/// stock `OnEnter` of its first button of that type and returns the tooltip title.
const PANE: &str = r#"
    function pane(questLog)
        QuestInfoFrame.questLog = questLog
        QuestInfoFrame.chooseItems = nil
        QuestInfoFrame.rewardsFrame = QuestInfoRewardsFrame
        QuestInfo_ShowRewards()
    end
    function hover(objectType)
        for _, button in ipairs(QuestInfoRewardsFrame.RewardButtons) do
            if button:IsShown() and button.objectType == objectType then
                GameTooltip:Hide()
                button:GetScript('OnEnter')(button)
                return GameTooltipTextLeft1:GetText()
            end
        end
    end
"#;

/// A currency that the client knows.
fn known_currency(env: &WowLuaEnv) -> (i32, String) {
    let sim = env.state().borrow();
    let row = sim
        .currency_info
        .values()
        .filter(|row| !row.is_header && !row.name.is_empty())
        .min_by_key(|row| row.currency_id);
    let row = row.expect("a seeded currency");
    (row.currency_id, row.name.clone())
}

fn run(env: &WowLuaEnv, script: &str) {
    env.exec(script).unwrap();
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

/// A selected quest with one item reward and one currency reward.
fn env_with_rewards() -> (WowLuaEnv, i32) {
    let env = classic_env();
    let (currency, _) = known_currency(&env);
    run(
        &env,
        &format!(
            r#"
            A_Admin.SetQuestLogEntry({QUEST}, 'Supplied rewards', false)
            local item = {{ name = 'Bread', texture = 'Interface\\Icons\\INV_Misc_Food_11',
                count = 1, quality = 1, isUsable = true, itemID = {BREAD} }}
            local currency = {{ currencyID = {currency}, name = 'Reward currency',
                texture = 'Interface\\Icons\\INV_Misc_Coin_01', amount = {AMOUNT} }}
            A_Admin.SetQuestLogRewardItems({QUEST}, {{ item }}, {{ currency }})
            "#
        ),
    );
    env.state().borrow_mut().selected_quest_log_id = Some(QUEST);
    run(&env, PANE);
    (env, currency)
}

#[test]
fn the_log_and_the_dialog_show_the_supplied_item_reward() {
    let (env, currency) = env_with_rewards();
    run(
        &env,
        &format!(
            r#"
            local bread = GetItemInfo({BREAD})
            assert(GetNumQuestLogRewards() == 1 and GetNumQuestRewards() == 1)
            local name, _, count, _, _, itemID = GetQuestLogRewardInfo(1)
            assert(name == 'Bread' and count == 1 and itemID == {BREAD}, tostring(itemID))
            assert(GetNumQuestLogRewardCurrencies({QUEST}) == 1)
            local _, _, amount, id = GetQuestLogRewardCurrencyInfo(1, {QUEST})
            assert(amount == {AMOUNT} and id == {currency}, tostring(id))
            assert(GetQuestLogRewardCurrencyInfo(2, {QUEST}) == nil)
            pane(true)
            assert(hover('item') == bread, tostring(hover('item')))
            pane(nil)
            assert(hover('item') == bread, tostring(hover('item')))
            -- The stock quest reward tooltip lines.
            GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
            QuestUtils_AddQuestCurrencyRewardsToTooltip({QUEST}, GameTooltip)
            local line = GameTooltipTextLeft1:GetText()
            assert(line and line:find('Reward currency', 1, true), tostring(line))
            "#
        ),
    );
}

#[test]
fn an_unknown_currency_is_refused() {
    let (env, _) = env_with_rewards();
    run(
        &env,
        &format!(
            r#"
            local row = {{ currencyID = 999999, name = 'No', texture = 'icon', amount = 1 }}
            assert(not pcall(A_Admin.SetQuestLogRewardItems, {QUEST}, {{}}, {{ row }}))
            assert(GetNumQuestLogRewards() == 1)
            -- Without the third argument the currency rows stay.
            A_Admin.SetQuestLogRewardItems({QUEST}, {{}})
            assert(GetNumQuestLogRewards() == 0)
            assert(GetNumQuestLogRewardCurrencies() == 1)
            "#
        ),
    );
}

/// Only the Mists frames make currency reward buttons.
#[cfg(feature = "client-mists")]
#[test]
fn the_reward_panel_shows_the_currency_reward_and_its_tooltip() {
    let (env, currency) = env_with_rewards();
    run(
        &env,
        &format!(
            r#"
            local name = C_CurrencyInfo.GetCurrencyInfo({currency}).name
            assert(GetNumRewardCurrencies() == 1)
            assert(GetQuestCurrencyID('reward', 1) == {currency})
            pane(true)
            assert(hover('currency') == name, tostring(hover('currency')))
            pane(nil)
            assert(hover('currency') == name, tostring(hover('currency')))
            "#
        ),
    );
}

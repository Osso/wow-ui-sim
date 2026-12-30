//! Item and currency rewards and the NPC quest window of the original quest frames
//! of Mists, Era and Anniversary, supplied through `A_Admin`.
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

/// `hoverLog()` returns the tooltip title of the first reward item in the quest log.
#[cfg(feature = "client-mists")]
const LOG_HOVER: &str = "function hoverLog() pane(true) return hover('item') end";

/// The quest log window of Era and Anniversary has its own reward buttons. Its stock code
/// never fills the shared reward panel.
#[cfg(not(feature = "client-mists"))]
const LOG_HOVER: &str = r#"
    function hoverLog()
        ShowUIPanel(QuestLogFrame)
        QuestLog_SetSelection(GetQuestLogIndexByID(GetQuestLogSelectedID()))
        assert(QuestLogItem1:IsVisible(), 'the log hides the reward item')
        GameTooltip:Hide()
        QuestLogItem1:GetScript('OnEnter')(QuestLogItem1)
        return GameTooltipTextLeft1:GetText()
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
    run(&env, LOG_HOVER);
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
            assert(hoverLog() == bread, tostring(hoverLog()))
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

/// The stock map tooltip names the type of a dungeon quest.
#[test]
fn the_quest_tag_gives_its_id_and_name() {
    let (env, currency) = env_with_rewards();
    for (tag, tag_id, name) in [(None, "nil", "nil"), (Some(81), "81", "'Dungeon'")] {
        let set_tag = |quest: &mut wow_ui_sim::lua_api::state::QuestLogEntry| quest.tag_id = tag;
        env.state()
            .borrow_mut()
            .quest_log_entries
            .entries
            .iter_mut()
            .filter(|quest| quest.quest_id == QUEST as i32)
            .for_each(set_tag);
        run(
            &env,
            &format!(
                r#"
                local tagID, tagName, worldQuestType = GetQuestTagInfo({QUEST})
                assert(tagID == {tag_id} and tagName == {name} and worldQuestType == nil)
                local markup = QuestUtils_GetQuestTypeTextureMarkupString({QUEST})
                assert((markup ~= nil) == (tagID ~= nil))
                "#
            ),
        );
    }
    run(
        &env,
        &format!(
            r#"
            assert(C_QuestLog.GetQuestInfo({QUEST}) == 'Supplied rewards')
            assert(C_QuestLog.GetQuestInfo(4000000) == nil)
            assert(GetNumRewardCurrencies() == 1)
            assert(GetQuestCurrencyID('reward', 1) == {currency})
            assert(select(3, GetQuestCurrencyInfo('reward', 1)) == {AMOUNT})
            SetSuperTrackedQuestID({QUEST})
            assert(GetSuperTrackedQuestID() == {QUEST})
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

/// Supplied by the admin seed: 80001 is ready to turn in, 80000 is not.
const READY_QUEST: u32 = 80_001;
const OPEN_QUEST: u32 = 80_000;
const WATER: u32 = 159;
const HEARTHSTONE: u32 = 6948;

/// `choose(index)` returns the stock choice button of the reward panel, `title(widget)`
/// runs its stock `OnEnter` and returns the tooltip title. `events` records turn-ins.
const DIALOG: &str = r#"
    function choose(index)
        for _, button in ipairs(QuestInfoRewardsFrame.RewardButtons) do
            if button:IsShown() and button.type == 'choice' and button:GetID() == index then
                return button
            end
        end
    end
    function title(widget)
        GameTooltip:Hide()
        widget:GetScript('OnEnter')(widget)
        return GameTooltip:NumLines() > 0 and GameTooltipTextLeft1:GetText() or nil
    end
    function row(name, itemID)
        return { name = name, texture = 'Interface\\Icons\\INV_Misc_Food_11',
            count = 1, quality = 1, isUsable = true, itemID = itemID }
    end
    events = {}
    local listener = CreateFrame('Frame')
    listener:RegisterEvent('QUEST_TURNED_IN')
    listener:SetScript('OnEvent', function(_, _, questID) events[#events + 1] = questID end)
"#;

fn env_with_dialog() -> WowLuaEnv {
    let env = classic_env();
    run(&env, DIALOG);
    env
}

/// A fixed reward and two choices on the ready quest, then its greeting title button.
fn open_reward_panel(env: &WowLuaEnv) {
    run(
        env,
        &format!(
            r#"
            A_Admin.SetQuestLogRewardItems({READY_QUEST}, {{ row('Bread', {BREAD}) }})
            A_Admin.SetQuestRewardChoices({READY_QUEST},
                {{ row('Water', {WATER}), row('Stone', {HEARTHSTONE}) }})
            A_Admin.OpenMultiQuestNpc()
            assert(QuestFrame:IsShown() and QuestFrameGreetingPanel:IsShown())
            QuestTitleButton1:Click()
            assert(QuestFrameRewardPanel:IsShown() and GetQuestID() == {READY_QUEST})
            "#
        ),
    );
}

#[test]
fn the_dialog_and_the_log_read_the_same_reward_rows() {
    let env = env_with_dialog();
    open_reward_panel(&env);
    run(
        &env,
        &format!(
            r#"
            assert(GetNumQuestRewards() == 1 and GetNumQuestChoices() == 2)
            assert(GetNumQuestLogChoices() == 2 and GetNumQuestLogChoices({READY_QUEST}) == 2)
            local name, _, count, _, _, itemID = GetQuestItemInfo('reward', 1)
            assert(name == 'Bread' and count == 1 and itemID == {BREAD}, tostring(itemID))
            for index, expected in ipairs({{ {WATER}, {HEARTHSTONE} }}) do
                local choiceName, _, _, _, _, id = GetQuestItemInfo('choice', index)
                local logName, _, _, _, _, logID = GetQuestLogChoiceInfo(index)
                assert(id == expected and logID == expected, tostring(id))
                assert(choiceName == logName)
                local link = GetQuestItemLink('choice', index)
                assert(link:find('item:' .. expected .. ':', 1, true), link)
                assert(GetQuestLogItemLink('choice', index) == link)
                assert(title(choose(index)) == GetItemInfo(expected))
            end
            assert(GetQuestItemInfo('choice', 3) == nil and GetQuestLogChoiceInfo(3) == nil)
            assert(GetQuestItemLink('reward', 1):find('item:{BREAD}:', 1, true))
            "#
        ),
    );
}

#[test]
fn the_stock_complete_button_claims_the_clicked_choice() {
    let env = env_with_dialog();
    open_reward_panel(&env);
    run(
        &env,
        &format!(
            r#"
            -- Without a choice the stock button refuses.
            QuestFrameCompleteQuestButton:Click()
            assert(#events == 0 and QuestFrame:IsShown())
            choose(2):Click()
            assert(QuestInfoFrame.itemChoice == 2)
            QuestFrameCompleteQuestButton:Click()
            assert(events[1] == {READY_QUEST} and #events == 1, #events)
            assert(not QuestFrame:IsShown())
            assert(GetNumQuestChoices() == 0 and GetQuestItemLink('choice', 1) == nil)
            "#
        ),
    );
}

#[test]
fn required_money_asks_before_the_turn_in_from_tbc() {
    let env = env_with_dialog();
    open_reward_panel(&env);
    run(
        &env,
        &format!(
            r#"
            assert(GetQuestMoneyToGet() == 0)
            A_Admin.SetQuestRequiredMoney({READY_QUEST}, 250)
            assert(GetQuestMoneyToGet() == 250, GetQuestMoneyToGet())
            choose(2):Click()
            QuestFrameCompleteQuestButton:Click()
            local popup = StaticPopup_FindVisible('CONFIRM_COMPLETE_EXPENSIVE_QUEST')
            if ClassicExpansionAtLeast(LE_EXPANSION_BURNING_CRUSADE) then
                assert(popup and #events == 0, 'asks before the turn-in')
                popup:GetButton1():Click()
            end
            assert(events[1] == {READY_QUEST} and #events == 1, #events)
            "#
        ),
    );
}

#[test]
fn the_quest_log_shows_the_required_money() {
    let env = classic_env();
    run(
        &env,
        &format!(
            r#"
            A_Admin.SetQuestRequiredMoney({READY_QUEST}, 250)
            local row = GetQuestLogIndexByID({READY_QUEST})
            assert(GetQuestLogRequiredMoney(row) == 250)
            assert(C_QuestLog.GetRequiredMoney({READY_QUEST}) == 250)
            ShowUIPanel(QuestLogFrame)
            QuestLog_SetSelection(row)
            assert(GetQuestLogRequiredMoney() == 250)
            assert(C_QuestLog.GetRequiredMoney() == 250)
            local money = QuestLogRequiredMoneyFrame or QuestInfoRequiredMoneyFrame
            assert(money:IsVisible(), 'the log hides the required money')
            "#
        ),
    );
}

#[test]
fn the_close_button_ends_the_quest_dialog_once() {
    let env = env_with_dialog();
    open_reward_panel(&env);
    run(
        &env,
        r#"
        assert(IsActiveQuestLegendary(1) == false)
        local finished = 0
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('QUEST_FINISHED')
        listener:SetScript('OnEvent', function() finished = finished + 1 end)
        QuestFrameCloseButton:Click()
        assert(not QuestFrame:IsShown() and finished == 1, finished)
        assert(GetNumQuestChoices() == 0)
        CloseQuest()
        assert(finished == 1)
        "#,
    );
}

/// One required bread on the unready quest, then its greeting title button.
fn open_progress_panel(env: &WowLuaEnv) {
    run(
        env,
        &format!(
            r#"
            A_Admin.OpenMultiQuestNpc()
            assert(A_Admin.SetQuestProgressRequirements({OPEN_QUEST}, {{
                money = 0, hideRequiredItems = false, currencies = {{}}, text = 'Bring bread.',
                items = {{ {{ name = 'Bread', texture = 'Interface\\Icons\\INV_Misc_Food_11',
                    requiredAmount = 2, hidden = false, itemID = {BREAD} }} }},
                portraitDisplayID = 0, portraitName = '', portraitText = '',
            }}))
            QuestTitleButton2:Click()
            assert(QuestFrameProgressPanel:IsShown())
            assert(QuestProgressText:GetText() == 'Bring bread.')
            assert(QuestProgressItem1:IsShown() and QuestProgressItem1Name:GetText() == 'Bread')
            local name, _, count, _, _, itemID = GetQuestItemInfo('required', 1)
            assert(name == 'Bread' and count == 2 and itemID == {BREAD}, tostring(itemID))
            assert(GetQuestItemLink('required', 1):find('item:{BREAD}:', 1, true))
            assert(title(QuestProgressItem1) == GetItemInfo({BREAD}))
            assert(not QuestFrameCompleteButton:IsEnabled())
            "#
        ),
    );
}

#[test]
fn the_progress_panel_shows_required_rows_and_completes_without_rewards() {
    let env = env_with_dialog();
    open_progress_panel(&env);
    run(
        &env,
        &format!("A_Admin.SetQuestLogEntry({OPEN_QUEST}, 'The Lost Expedition', true)"),
    );
    env.fire_event("QUEST_PROGRESS").unwrap();
    run(
        &env,
        &format!(
            r#"
            QuestFrameCompleteButton:Click()
            assert(QuestFrameRewardPanel:IsShown())
            assert(GetNumQuestRewards() == 0 and GetNumQuestChoices() == 0)
            assert(GetQuestItemInfo('reward', 1) == nil and GetQuestItemInfo('required', 1) == nil)
            assert(choose(1) == nil)
            QuestFrameCompleteQuestButton:Click()
            assert(events[1] == {OPEN_QUEST} and not QuestFrame:IsShown())
            "#
        ),
    );
}

#[test]
fn a_quest_without_supplied_rewards_has_no_rows_in_the_log() {
    let env = env_with_dialog();
    run(
        &env,
        &format!(
            r#"
            A_Admin.SetQuestLogEntry({QUEST}, 'No rewards', false)
            assert(GetNumQuestLogRewards() == 0 and GetNumQuestLogChoices({QUEST}) == 0)
            assert(GetQuestLogRewardInfo(1, {QUEST}) == nil)
            assert(GetQuestLogChoiceInfo(1, {QUEST}) == nil)
            assert(GetQuestLogItemLink('choice', 1, {QUEST}) == nil)
            assert(GetQuestLogItemLink('reward', 1, {QUEST}) == nil)
            "#
        ),
    );
}

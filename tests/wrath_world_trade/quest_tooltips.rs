use super::{open_env, run};

/// The seeded Wrath quest with two reward choices: Linen Cloth and Lesser Healing Potion.
const CHOICE_QUEST: u32 = 80000;

#[test]
fn a_quest_reward_button_and_a_watched_quest_item_show_their_tooltips() {
    let env = open_env();
    {
        let mut sim = env.state().borrow_mut();
        sim.selected_quest_log_id = Some(CHOICE_QUEST);
        let entries = &sim.quest_log_entries.entries;
        let entry = entries.iter().find(|e| e.quest_id == CHOICE_QUEST as i32);
        let offer = entry.cloned();
        sim.pending_quest_offer = offer;
    }
    run(
        &env,
        r#"
        local function hover(widget)
            GameTooltip:Hide()
            widget:GetScript('OnEnter')(widget)
            return GameTooltip:NumLines() > 0 and GameTooltipTextLeft1:GetText() or nil
        end
        local function button(name, template, id)
            local frame = CreateFrame('Button', name, UIParent, template)
            frame.rewardType, frame.type = 'item', 'choice'
            frame:SetID(id)
            return frame
        end
        local log = button('LogReward', 'QuestLogRewardItemTemplate', 1)
        assert(hover(log) == 'Linen Cloth', tostring(hover(log)))
        local dialog = button('DialogReward', 'QuestInfoRewardItemTemplate', 2)
        QuestInfoFrame.tooltip, QuestInfoFrame.questLog = 'GameTooltip', nil
        assert(hover(dialog) == 'Lesser Healing Potion', tostring(hover(dialog)))
        -- No native rule for Wrath: an invalid row raises no error.
        GameTooltip:SetQuestItem('choice', 9)
        GameTooltip:SetQuestLogItem('reward', 9)
        assert(GameTooltipTextLeft1:GetText() == 'Lesser Healing Potion')

        A_Admin.SetQuestLogSpecialItem(1, 6948)
        local watched = CreateFrame('Button', 'WatchedItem', UIParent)
        watched:SetScript('OnEnter', WatchFrameItem_OnEnter)
        watched:SetID(1)
        assert(hover(watched) == 'Hearthstone', tostring(hover(watched)))
        "#,
    );
}

#[test]
fn a_reward_spell_button_shows_the_spell_in_the_dialog_and_in_the_log() {
    let env = open_env();
    {
        let mut sim = env.state().borrow_mut();
        sim.selected_quest_log_id = Some(CHOICE_QUEST);
        let entries = &mut sim.quest_log_entries.entries;
        let entry = entries
            .iter_mut()
            .find(|e| e.quest_id == CHOICE_QUEST as i32);
        let entry = entry.unwrap();
        entry.reward_spell = Some(wow_ui_sim::lua_api::state::QuestRewardSpell {
            spell_id: 133,
            texture: "Interface\\Icons\\Spell_Fire_FlameBolt".into(),
            name: "Fireball".into(),
            is_trade_skill: false,
            is_learned: false,
        });
        let offer = Some(entry.clone());
        sim.pending_quest_offer = offer;
    }
    run(
        &env,
        r#"
        local spell = GetSpellInfo(133)
        local function hover(template)
            GameTooltip:Hide()
            local button = CreateFrame('Button', nil, UIParent, template)
            button.rewardType = 'spell'
            button:GetScript('OnEnter')(button)
            return GameTooltip:NumLines() > 0 and GameTooltipTextLeft1:GetText() or nil
        end
        assert(hover('QuestLogRewardItemTemplate') == spell)
        assert(hover('QuestItemTemplate') == spell)
        "#,
    );
}

#[test]
fn the_supplied_reward_spell_reaches_the_quest_log_getter() {
    let env = open_env();
    env.state().borrow_mut().selected_quest_log_id = Some(CHOICE_QUEST);
    run(
        &env,
        r#"
        assert(GetQuestLogRewardSpell() == nil)
        A_Admin.SetQuestLogRewardItems(80000, {}, nil, { spellID = 133, name = 'Taught',
            texture = 'Interface\\Icons\\INV_Misc_QuestionMark',
            isTradeSkill = false, isLearned = true })
        local texture, name, isTradeSkill, isLearned = GetQuestLogRewardSpell()
        assert(texture == 'Interface\\Icons\\INV_Misc_QuestionMark' and name == 'Taught')
        assert(isTradeSkill == false and isLearned == true)
        -- Without the fourth argument the spell stays.
        A_Admin.SetQuestLogRewardItems(80000, {})
        assert(select(2, GetQuestLogRewardSpell()) == 'Taught')
        "#,
    );
}

#[test]
fn the_stock_progress_panel_shows_the_supplied_required_row() {
    let env = open_env();
    run(
        &env,
        r#"
        A_Admin.SetQuestLogEntry(80000, 'Wrath required', false)
        A_Admin.OpenMultiQuestNpc()
        assert(A_Admin.SetQuestProgressRequirements(80000, {
            money = 0, hideRequiredItems = false, currencies = {}, text = 'Bring cloth.',
            items = { { name = 'Linen Cloth', texture = 'Interface\\Icons\\INV_Fabric_Linen_01',
                requiredAmount = 2, hidden = false, itemID = 2589 } },
            portraitDisplayID = 0, portraitName = '', portraitText = '',
        }))
        SelectActiveQuest(2)
        assert(QuestFrame:IsShown() and QuestFrameProgressPanel:IsShown())
        assert(QuestProgressItem1:IsShown() and QuestProgressItem1Name:GetText() == 'Linen Cloth')
        assert(select('#', GetQuestItemInfo('required', 1)) == 5)
        assert(select(3, GetQuestItemInfo('required', 1)) == 2)
        assert(GetQuestItemLink('required', 1):find('item:2589:', 1, true))
        -- The 3.3.5 item template shows no tooltip for a button without `rewardType`.
        GameTooltip:SetOwner(QuestProgressItem1, 'ANCHOR_RIGHT')
        GameTooltip:SetQuestItem('required', 1)
        assert(GameTooltipTextLeft1:GetText() == 'Linen Cloth')
        "#,
    );
}

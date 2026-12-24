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

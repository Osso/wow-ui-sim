//! The page of suggestions of the adventure journal. Contract: `docs/specs/adventure-journal.md`.
#![cfg(feature = "retail-12-1-5")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn open_journal() -> WowLuaEnv {
    let env = crate::common::panel_fixtures::started_panel_env();
    env.exec(
        r#"
        C_AddOns.LoadAddOn('Blizzard_EncounterJournal')
        ShowUIPanel(EncounterJournal)
        EJSuggestFrame_OpenFrame()
        Page = EncounterJournal.suggestFrame
        function Title(place) return Page['Suggestion' .. place].centerDisplay.title.text:GetText() end
        "#,
    )
    .unwrap();
    env
}

#[test]
fn only_the_large_card_moves_with_the_arrows() {
    open_journal()
        .exec(
            r#"
            assert(Title(3) == 'Trading Post, Open for Business', Title(3))
            assert(Title(2) == 'Random Dungeon' and Title(1) == 'Training Grounds')
            assert(Page.Suggestion3.icon:GetTexture() == 4696085)
            assert(not Page.Suggestion3.centerDisplay.button:IsShown(), 'the trading post has no button')
            assert(Page.Suggestion2.centerDisplay.button:GetText() == 'Join Group')
            assert(C_AdventureJournal.GetNumAvailableSuggestions() == 1)
            assert(not Page.Suggestion1.nextButton:IsEnabled())
            A_Admin.SetAdventureJournalSuggestions(852, 857, 856, 854, 642)
            assert(Title(1) == 'Mythic Dungeon' and Page.Suggestion1.nextButton:IsEnabled())
            Page.Suggestion1.nextButton:Click()
            assert(Title(1) == 'Mythic Keystones' and Title(2) == 'Random Dungeon')
            Page.Suggestion1.nextButton:Click()
            assert(Title(1) == 'Training Grounds' and not Page.Suggestion1.nextButton:IsEnabled())
            Page.Suggestion1.prevButton:Click()
            assert(Title(1) == 'Mythic Keystones')
            "#,
        )
        .unwrap();
}

#[test]
fn the_offset_stays_in_the_list_and_a_table_is_used_again() {
    open_journal()
        .exec(
            r#"
            local journal = C_AdventureJournal
            local ok, message = pcall(journal.SetPrimaryOffset, 1)
            assert(not ok and message:find('C_AdventureJournal.SetPrimaryOffset() invalid offset(1)', 1, true), message)
            assert(pcall(journal.SetPrimaryOffset, -0.5) and not pcall(journal.SetPrimaryOffset, -1))
            A_Admin.SetAdventureJournalSuggestions(642)
            assert(not pcall(journal.SetPrimaryOffset, 0), 'no suggestion for the large card')
            local output = {old = true}
            assert(journal.GetSuggestions(output) == output and output.old == nil)
            assert(output[1].title == 'Trading Post, Open for Business' and output[2] == nil and output[3] == nil)
            assert(output[1].buttonText == nil and output[1].difficultyID == nil)
            assert(journal.GetSuggestions()[1].iconPath == 4696085)
            "#,
        )
        .unwrap();
}

#[test]
fn a_new_list_refreshes_the_page_with_a_notice() {
    open_journal()
        .exec(
            r#"
            local listener, seen = CreateFrame('Frame'), {}
            listener:RegisterEvent('AJ_REFRESH_DISPLAY')
            listener:SetScript('OnEvent', function(_, _, notice) seen[#seen + 1] = tostring(notice) end)
            local function Seen()
                local text = table.concat(seen, ',')
                seen = {}
                return text
            end
            A_Admin.SetAdventureJournalSuggestions(852, 854, 642)
            assert(Seen() == '', 'the same list')
            A_Admin.SetAdventureJournalSuggestions(852, 854, 642, 859)
            assert(Seen() == 'false')
            C_AdventureJournal.SetPrimaryOffset(1)
            C_AdventureJournal.SetPrimaryOffset(1)
            assert(Seen() == 'false')
            C_AdventureJournal.UpdateSuggestions(true)
            assert(Seen() == '')
            A_Admin.SetAdventureJournalSuggestions(852, 854, 642, 7)
            assert(Seen() == 'false,true', 'a new zone after a new level')
            A_Admin.SetAdventureJournalSuggestions()
            assert(Seen() == 'true')
            "#,
        )
        .unwrap();
}

#[test]
fn a_card_button_opens_the_window_of_its_action() {
    let env = open_journal();
    env.exec(
        r#"
        Listener, Seen = CreateFrame('Frame'), {}
        for _, event in ipairs({'AJ_DUNGEON_ACTION', 'AJ_QUEST_LOG_OPEN', 'AJ_PVP_TRAINING_GROUNDS_ACTION',
            'AJ_PVP_SPECIAL_BG_ACTION'}) do
            Listener:RegisterEvent(event)
        end
        Listener:SetScript('OnEvent', function(_, event, id) Seen[#Seen + 1] = event .. ':' .. tostring(id) end)
        Page.Suggestion2.centerDisplay.button:Click()
        assert(Seen[1] == 'AJ_DUNGEON_ACTION:2746', Seen[1])
        assert(PVEFrame:IsShown() and LFDParentFrame:IsShown())
        C_AdventureJournal.ActivateEntry(3)
        assert(Seen[2] == 'AJ_PVP_TRAINING_GROUNDS_ACTION:nil', Seen[2])
        A_Admin.SetAdventureJournalSuggestions(522, 859)
        C_AdventureJournal.ActivateEntry(1)
        assert(Seen[3] == 'AJ_PVP_SPECIAL_BG_ACTION:nil', Seen[3])
        C_AdventureJournal.ActivateEntry(2)
        assert(#Seen == 3, 'the player does not have the quest')
        "#,
    )
    .unwrap();
    complete_quest(&env, 93909);
    env.exec(
        "C_AdventureJournal.ActivateEntry(2) assert(Seen[4] == 'AJ_QUEST_LOG_OPEN:93909', Seen[4])",
    )
    .unwrap();
}

fn complete_quest(env: &WowLuaEnv, quest_id: i32) {
    let mut sim = env.state().borrow_mut();
    sim.quest_log_entries.completed_quest_ids.insert(quest_id);
}

#[test]
fn a_zone_with_a_known_quest_asks_the_player_to_go_on() {
    let env = open_journal();
    env.exec(
        r#"
        A_Admin.SetAdventureJournalSuggestions(7)
        Card = Page.Suggestion3.centerDisplay
        assert(Card.button:GetText() == 'Start Quest')
        "#,
    )
    .unwrap();
    complete_quest(&env, 28571);
    env.exec(
        r#"
        EJSuggestFrame_RefreshDisplay()
        assert(Card.description.text:GetText() == 'Continue your adventures in Hillsbrad Foothills!')
        assert(Card.button:GetText() == 'Open Quest Log')
        "#,
    )
    .unwrap();
}

#[test]
fn a_card_shows_the_reward_of_its_suggestion() {
    open_journal()
        .exec(
            r#"
            local journal = C_AdventureJournal
            assert(not Page.Suggestion3.reward:IsShown() and select('#', journal.GetReward(1)) == 0)
            A_Admin.SetAdventureJournalSuggestions(859, 237)
            local reward = Page.Suggestion3.reward
            assert(reward:IsShown() and reward.data.currencyType == 3028 and reward.data.currencyQuantity == 1)
            assert(reward.icon:GetTexture() == C_CurrencyInfo.GetCurrencyInfo(3028).iconFileID)
            assert(journal.GetReward(2).itemID == 23247 and journal.GetReward(2).isRewardTable == nil)
            assert(select('#', journal.GetReward(3)) == 0, 'an empty place')
            local ok, message = pcall(journal.GetReward, 4)
            assert(not ok and message:find('Invalid adventure journal index.', 1, true))
            ok, message = pcall(journal.GetReward)
            assert(not ok and message:find('Usage: C_AdventureJournal.GetReward( index )', 1, true))
            "#,
        )
        .unwrap();
}

#[test]
fn the_reward_of_a_dungeon_is_its_loot() {
    open_journal()
        .exec(
            r#"
            A_Admin.SetPlayerLevel(90)
            -- The page reads the rewards again only on this event.
            A_Admin.FireEvent('AJ_REWARD_DATA_RECEIVED')
            local suggestion, reward = C_AdventureJournal.GetSuggestions()[2], C_AdventureJournal.GetReward(2)
            assert(suggestion.isRandomDungeon and suggestion.difficultyID == 1 and suggestion.expansionLevel == 12,
                strjoin(' ', 'suggestion', tostringall(suggestion.isRandomDungeon, suggestion.difficultyID, suggestion.expansionLevel)))
            assert(reward.isRewardTable and reward.itemLevel > 1 and reward.currencyType == nil,
                strjoin(' ', 'reward', tostringall(reward.isRewardTable, reward.itemLevel, reward.currencyType, reward.itemID)))
            assert(reward.itemLink:find('item:' .. reward.itemID, 1, true), 'item link')
            AdventureJournal_Reward_OnEnter(Page.Suggestion2.reward)
            assert(EncounterJournalTooltip:IsShown(), 'tooltip')
            "#,
        )
        .unwrap();
}

#[test]
fn a_reward_item_needs_its_condition() {
    open_journal()
        .exec(
            r#"
            A_Admin.SetAdventureJournalSuggestions(366)
            local reward = C_AdventureJournal.GetReward(1)
            assert(reward and reward.itemID == nil, 'a table without the item')
            A_Admin.SetAdventureJournalMetConditions(154805)
            assert(C_AdventureJournal.GetReward(1).itemID == 274714)
            A_Admin.SetAdventureJournalMetConditions(146949, 154805)
            assert(C_AdventureJournal.GetReward(1).itemID == 250116)
            "#,
        )
        .unwrap();
}

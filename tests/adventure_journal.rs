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
fn the_page_shows_the_rows_of_the_client_and_its_arrows_turn_it() {
    open_journal()
        .exec(
            r#"
            assert(Title(1) == 'Trading Post, Open for Business', Title(1))
            assert(Title(2) == 'Random Dungeon' and Title(3) == 'Training Grounds')
            assert(Page.Suggestion1.icon:GetTexture() == 4696085)
            assert(not Page.Suggestion1.button:IsShown(), 'the trading post has no button')
            assert(Page.Suggestion2.centerDisplay.button:GetText() == 'Join Group')
            EJSuggestFrame_NextSuggestion()
            assert(Title(1) == 'Random Dungeon' and Page.Suggestion1.button:IsShown())
            EJSuggestFrame_PrevSuggestion()
            assert(Title(1) == 'Trading Post, Open for Business')
            C_AdventureJournal.SetPrimaryOffset(99)
            assert(C_AdventureJournal.GetPrimaryOffset() == 2)
            "#,
        )
        .unwrap();
}

#[test]
fn a_card_button_opens_the_window_of_its_action() {
    open_journal()
        .exec(
            r#"
            local listener, seen = CreateFrame('Frame'), {}
            for _, event in ipairs({'AJ_DUNGEON_ACTION', 'AJ_QUEST_LOG_OPEN', 'AJ_PVP_TRAINING_GROUNDS_ACTION'}) do
                listener:RegisterEvent(event)
            end
            listener:SetScript('OnEvent', function(_, event, id) seen[#seen + 1] = event .. ':' .. tostring(id) end)
            Page.Suggestion2.centerDisplay.button:Click()
            assert(seen[1] == 'AJ_DUNGEON_ACTION:2746', seen[1])
            assert(PVEFrame:IsShown() and LFDParentFrame:IsShown())
            C_AdventureJournal.ActivateEntry(1)
            assert(seen[2] == 'AJ_PVP_TRAINING_GROUNDS_ACTION:nil', seen[2])
            A_Admin.SetAdventureJournalSuggestions(859)
            C_AdventureJournal.ActivateEntry(3)
            assert(seen[3] == 'AJ_QUEST_LOG_OPEN:93909', seen[3])
            "#,
        )
        .unwrap();
}

#[test]
fn a_card_shows_the_currency_of_its_reward() {
    open_journal()
        .exec(
            r#"
            assert(not Page.Suggestion1.reward:IsShown())
            A_Admin.SetAdventureJournalSuggestions(852, 859)
            local reward = Page.Suggestion1.reward
            assert(reward:IsShown() and reward.data.currencyType == 3028 and reward.data.currencyQuantity == 1)
            assert(reward.icon:GetTexture() == C_CurrencyInfo.GetCurrencyInfo(3028).iconFileID)
            assert(C_AdventureJournal.GetReward(1) == nil and C_AdventureJournal.GetReward(9) == nil)
            local ok, message = pcall(C_AdventureJournal.GetReward)
            assert(not ok and message:find('Usage: C_AdventureJournal.GetReward( index )', 1, true))
            "#,
        )
        .unwrap();
}

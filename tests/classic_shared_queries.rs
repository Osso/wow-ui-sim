//! Stock Classic consumers of queries that have the same model on every later client.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::c_api::pet_battle_runtime_model::PetBattleRequest;
use wow_ui_sim::lua_api::WowLuaEnv;

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

#[test]
fn the_unit_menu_offers_a_pet_battle_only_to_an_eligible_pair() {
    let env = classic_env();
    run(
        &env,
        r#"
        A_Admin.SetTarget("Liora", 60, 1, false)
        local button = UnitPopupPetBattleDuelButtonMixin
        assert(not button:CanShow({unit = "target"}))
        A_Admin.SetPetBattleDuelEligibility(UnitGUID("player"), UnitGUID("target"), true)
        assert(button:CanShow({unit = "target"}))
        button:OnClick({unit = "target"})
        "#,
    );
    assert_eq!(
        env.state().borrow().pet_battles.runtime.requests,
        [PetBattleRequest::StartDuel {
            unit: "target".into(),
            exact_match: true
        }]
    );
}

#[test]
fn a_chat_line_marks_only_a_timerunning_sender() {
    run(
        &classic_env(),
        r#"
        local function say(text, guid)
            local arguments = {text, "Muradin", "", "", "", "", 0, 0, "", 0, 1, guid}
            ChatFrame1:Clear()
            A_Admin.FireEvent("CHAT_MSG_SAY", unpack(arguments, 1, 12))
            assert(ChatFrame1:GetNumMessages() == 1, text)
            return ChatFrame1:GetMessageInfo(1)
        end
        local guid = "Player-1-00000002"
        assert(not say("before", guid):find("timerunning-glues-icon", 1, true))
        A_Admin.SetChatTimerunningPlayer(guid, true)
        assert(say("after", guid):find("timerunning-glues-icon", 1, true))
        assert(not say("other", "Player-1-00000003"):find("timerunning-glues-icon", 1, true))
        "#,
    );
}

#[test]
fn the_disable_chat_setting_follows_the_account() {
    run(
        &classic_env(),
        r#"
        local setting = assert(Settings.GetSetting("PROXY_DISABLE_CHAT"))
        assert(setting:GetValue() == false)
        A_Admin.SetChatDisabled(true)
        assert(setting:GetValue() == true)
        C_SocialRestrictions.SetChatDisabled(false)
        assert(setting:GetValue() == false)
        "#,
    );
}

#[test]
fn a_url_index_link_opens_the_supplied_address() {
    let env = classic_env();
    let address = "https://example.invalid/help".to_owned();
    env.state()
        .borrow_mut()
        .indexed_urls
        .insert((41, None), address.clone());
    run(
        &env,
        r#"SetItemRef("urlIndex:41", "|HurlIndex:41|h[Help]|h", "LeftButton")"#,
    );
    assert_eq!(env.state().borrow().last_launched_url, Some(address));
}

#[test]
fn the_performance_tooltip_shows_the_supplied_protocols() {
    run(
        &classic_env(),
        r#"
        A_Admin.SetPerformanceProtocolTypes(2, 1)
        MainMenuBarPerformanceBarFrame_OnEnter(MainMenuMicroButton)
        local expected = MAINMENUBAR_COMMUNICATION_PROTOCOL_LABEL:format("UDP", "TCP")
        for line = 1, GameTooltip:NumLines() do
            if _G["GameTooltipTextLeft" .. line]:GetText() == expected then return end
        end
        error("no protocol line")
        "#,
    );
}

#[test]
fn the_game_menu_takes_the_gamepad_cursor_only_for_a_gamepad_player() {
    run(
        &classic_env(),
        r#"
        ShowUIPanel(GameMenuFrame)
        assert(GameMenuFrame:IsShown() and not IsGamePadCursorControlEnabled(), "mouse player")
        HideUIPanel(GameMenuFrame)
        A_Admin.SetUsingGamepad(true)
        ShowUIPanel(GameMenuFrame)
        assert(IsGamePadCursorControlEnabled(), "open menu")
        HideUIPanel(GameMenuFrame)
        assert(not IsGamePadCursorControlEnabled(), "closed menu")
        "#,
    );
}

#[test]
fn a_large_item_count_is_abbreviated_on_the_stock_button() {
    run(
        &classic_env(),
        r#"
        local button = CreateFrame("Button", "LargeCountButton", UIParent, "ItemButtonTemplate")
        SetItemButtonCount(button, 123456, true)
        assert(LargeCountButtonCount:GetText() == AbbreviateNumbers(123456))
        assert(LargeCountButtonCount:GetText() ~= "123456")
        "#,
    );
}

#[test]
fn text_and_spell_queries_answer_from_the_client_data() {
    run(
        &classic_env(),
        r#"
        SIM_SHARED_TOKEN, SIM_SHARED_TOKEN_FEMALE = "neutral", "female"
        assert(GetText("SIM_SHARED_TOKEN", 2) == "neutral")
        assert(GetText("SIM_SHARED_TOKEN", 3) == "female")
        SIM_SHARED_TOKEN_P1 = "plural"
        assert(GetText("SIM_SHARED_TOKEN", 2, 1) == "neutral")
        assert(GetText("SIM_SHARED_TOKEN", 3, 2) == "plural", "the plural is before the gender")
        SIM_SHARED_TOKEN_P1_FEMALE = "plural female"
        assert(GetText("SIM_SHARED_TOKEN", 3, 2) == "plural female")
        assert(GetText("SIM_SHARED_UNKNOWN", 3) == "" and not pcall(GetText))
        assert(select('#', GetCallPetSpellInfo(883)) == 0)
        A_Admin.SetCallPetSpellInfo(883, 0, "Kado")
        local slot, pet = GetCallPetSpellInfo(883)
        assert(slot == 0 and pet == "Kado")
        local name, _, icon, _, _, _, id = GetSpellInfo(133)
        assert(name == "Fireball" and icon and id == 133)
        assert(GetSpellInfo(999999999) == nil)
        assert(Sound_GameSystem_RestartSoundSystem() == nil)
        "#,
    );
}

#[test]
fn an_automatic_quest_popup_is_kept_until_it_is_removed() {
    run(
        &classic_env(),
        r#"
        assert(GetNumAutoQuestPopUps() == 0)
        A_Admin.SetQuestLogEntry(990002, "Popup fixture", true)
        assert(AddAutoQuestPopUp(990002, "COMPLETE"))
        local quest, kind = GetAutoQuestPopUp(1)
        assert(GetNumAutoQuestPopUps() == 1 and quest == 990002 and kind == "COMPLETE")
        RemoveAutoQuestPopUp(990002)
        assert(GetNumAutoQuestPopUps() == 0)
        "#,
    );
}

/// Only Mists has the button of the three clients.
#[cfg(feature = "client-mists")]
#[test]
fn the_achievement_button_needs_an_earned_achievement() {
    run(
        &classic_env(),
        r#"
        UpdateMicroButtons()
        assert(AchievementMicroButton:IsEnabled(), "earned")
        A_Admin.SetCanShowAchievementUI(false)
        UpdateMicroButtons()
        assert(not AchievementMicroButton:IsEnabled(), "not allowed")
        "#,
    );
}

#[cfg(feature = "client-mists")]
#[test]
fn the_open_profession_checks_only_its_spell_book_slot() {
    run(
        &classic_env(),
        r#"
        local function selected()
            local ids = {}
            for tab = 1, GetNumSpellTabs() do
                local _, _, offset, count = GetSpellTabInfo(tab)
                for slot = offset + 1, offset + count do
                    if IsSelectedSpellBookItem(slot, "spell") then
                        table.insert(ids, (select(2, GetSpellBookItemInfo(slot, "spell"))))
                    end
                end
            end
            return ids
        end
        assert(#selected() == 0, "no window")
        CastSpellByID(2018)
        assert(TradeSkillFrame:IsVisible(), "window opens")
        local ids = selected()
        assert(#ids == 1 and ids[1] == 2018, #ids)
        "#,
    );
}

/// Clean-room answer 642: only a seek or `ClearEntries` moves the entry cursor.
#[test]
fn a_filter_change_keeps_the_current_combat_log_entry() {
    run(
        &classic_env(),
        r#"
        A_Admin.SetCombatLogEntries({{1, "SPELL_HEAL"}, {2, "SWING_DAMAGE"}, {3, "SPELL_HEAL"}})
        C_CombatLog.ClearEventFilters()
        assert(C_CombatLog.SeekToNewestEntry() and C_CombatLog.SeekToPreviousEntry())
        assert(select(2, C_CombatLog.GetCurrentEntryInfo()) == "SWING_DAMAGE")
        C_CombatLog.AddEventFilter("SPELL_HEAL")
        assert(C_CombatLog.GetCurrentEntryInfo() == 2, "the filter hides the entry, but no seek ran")
        assert(C_CombatLog.SeekToNewestEntry() and C_CombatLog.GetCurrentEntryInfo() == 3)
        C_CombatLog.ClearEventFilters()
        assert(C_CombatLog.GetCurrentEntryInfo() == 3)
        C_CombatLog.ClearEntries()
        assert(select('#', C_CombatLog.GetCurrentEntryInfo()) == 0)
        "#,
    );
}

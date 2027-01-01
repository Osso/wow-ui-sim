//! Vendor character select and character create screens of the Classic clients,
//! driven through their own controls against the simulator roster.

#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::common;
use crate::common::blizzard_ui_dir;
use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::{run_extra_update_ticks, settle_headless_startup};

fn boot(screen: ScreenKind, configure: impl FnOnce(&WowLuaEnv)) -> WowLuaEnv {
    let env = WowLuaEnv::new_for_screen(screen).expect("create Glue environment");
    configure(&env);
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(screen);
    let ui = blizzard_ui_dir();
    for (name, toc_path) in discover_blizzard_addons_for_screen(&ui, screen) {
        load_addon(&env.loader_env(), &toc_path)
            .unwrap_or_else(|error| panic!("load {name}: {error}"));
    }
    env.apply_post_load_workarounds();
    settle_headless_startup(&env);
    run_extra_update_ticks(&env, 3);
    env
}

fn empty_roster(env: &WowLuaEnv) {
    for friend in &mut env.state().borrow_mut().bnet_friends {
        friend.game_accounts.clear();
    }
}

fn assert_no_lua_errors(env: &WowLuaEnv) {
    let state = env.state().borrow();
    assert!(state.lua_errors.is_empty(), "{:#?}", state.lua_errors);
}

fn check(env: &WowLuaEnv, condition: &str) {
    let holds: bool = env
        .eval(&format!("return not not ({condition})"))
        .unwrap_or_else(|error| panic!("{condition}: {error}"));
    assert!(
        holds,
        "{condition}; errors: {:#?}",
        env.state().borrow().lua_errors
    );
}

fn run(env: &WowLuaEnv, script: &str) {
    env.exec(script)
        .unwrap_or_else(|error| panic!("{script}: {error}"));
    run_extra_update_ticks(env, 3);
}

fn click(env: &WowLuaEnv, button: &str) {
    run(env, &format!("{button}:Click()"));
}

/// Click the shown race or class button that carries `id`.
fn click_choice(env: &WowLuaEnv, prefix: &str, key: &str, id: u32) {
    let script = format!(
        "for i = 1, 30 do
            local button = _G['{prefix}' .. i]
            if button and button:IsShown() and button.{key} == {id} then
                return button:Click()
            end
        end
        error('no {prefix} with {key} {id}')"
    );
    run(env, &script);
}

/// Dwarf female priest, named and accepted. Mists names on its second state.
fn create_dwarf_priest(env: &WowLuaEnv) {
    click_choice(env, "CharacterCreateRaceButton", "raceID", 3);
    click(env, "CharacterCreateGenderButtonFemale");
    click_choice(env, "CharacterCreateClassButton", "classID", 5);
    run(
        env,
        "if not CharacterCreateNameEdit:IsVisible() then CharCreateOkayButton:Click() end",
    );
    run(env, "CharacterCreateNameEdit:SetText('Testpriest')");
    click(env, "CharCreateOkayButton");
}

#[test]
fn classic_character_select_lists_and_selects_the_roster() {
    test_timeout! {
      common::with_shared_workload(|| {
        let env = boot(ScreenKind::CharacterSelect, |_| {});
        check(&env, "GlueParent_GetCurrentScreen() == 'charselect'");
        check(&env, "CharacterSelect:IsShown() and GetNumCharacters() == 2");
        check(&env, "CharSelectCharacterButton1.buttonText.name:GetText():find('Uther', 1, true)");
        check(&env, "CharacterSelect.selectedIndex == 1 and CharacterSelect.createIndex == 3");
        click(&env, "CharSelectCharacterButton2");
        check(&env, "CharacterSelect.selectedIndex == 2 and GetCharacterSelection() == 2");
        assert_no_lua_errors(&env);
      })
    }
}

#[test]
fn token_limited_mode_shows_the_account_upgrade_button() {
    test_timeout! {
      common::with_shared_workload(|| {
        let env = boot(ScreenKind::CharacterSelect, |_| {});
        check(&env, "IsNavBarEnabled() and not CharSelectAccountUpgradeButton:IsShown()");
        run(&env, "A_Admin.SetCharacterListFlags(true, true); AccountUpgradePanel_Update()");
        check(&env, "CharSelectAccountUpgradeButton:IsShown()");
        run(&env, "A_Admin.SetCharacterListFlags(true, false); AccountUpgradePanel_Update()");
        check(&env, "not CharSelectAccountUpgradeButton:IsShown()");
        assert_no_lua_errors(&env);
      })
    }
}

/// Runs before the stock frames load, so its handler sees each list event first.
fn record_pending_in_list_events(env: &WowLuaEnv) {
    env.set_screen_mode(ScreenKind::CharacterSelect);
    check(env, "IsCharacterListUpdatePending()");
    env.exec(
        r#"
        pendingInListEvents = {}
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("CHARACTER_LIST_UPDATE")
        listener:SetScript("OnEvent", function()
            table.insert(pendingInListEvents, tostring(IsCharacterListUpdatePending()))
        end)
        "#,
    )
    .unwrap();
}

#[test]
fn classic_character_list_is_pending_until_its_event() {
    test_timeout! {
      common::with_shared_workload(|| {
        let env = boot(ScreenKind::CharacterSelect, record_pending_in_list_events);
        let first_name = "CharSelectCharacterButton1.buttonText.name";
        check(&env, "#pendingInListEvents > 0 and not IsCharacterListUpdatePending()");
        check(&env, &format!("{first_name}:GetText():find('Uther', 1, true)"));

        run(&env, &format!("{first_name}:SetText('') CharacterSelect_UpdateIfUpdateIsNotPending()"));
        check(&env, &format!("{first_name}:GetText():find('Uther', 1, true)"));

        env.exec("wipe(pendingInListEvents) GetCharacterListUpdate()").unwrap();
        check(&env, "IsCharacterListUpdatePending() and #pendingInListEvents == 0");
        run_extra_update_ticks(&env, 3);
        check(&env, "#pendingInListEvents == 1 and not IsCharacterListUpdatePending()");
        check(&env, "not tContains(pendingInListEvents, 'true')");
        assert_no_lua_errors(&env);
      })
    }
}

#[test]
fn classic_character_delete_dialog_removes_the_selected_character() {
    test_timeout! {
      common::with_shared_workload(|| {
        let env = boot(ScreenKind::CharacterSelect, |_| {});
        click(&env, "CharSelectCharacterButton2");
        click(&env, "CharacterSelectDeleteButton");
        check(&env, "CharacterDeleteDialog:IsShown()");
        run(&env, "CharacterDeleteEditBox:SetText(DELETE_CONFIRM_STRING)");
        check(&env, "CharacterDeleteButton1:IsEnabled()");
        click(&env, "CharacterDeleteButton1");
        check(&env, "GetNumCharacters() == 1 and GetCharacterInfo(1) == 'Uther'");
        check(&env, "not CharacterDeleteDialog:IsShown()");
        assert_no_lua_errors(&env);
      })
    }
}

/// Record the roster events with their arguments in `roster_events`.
fn record_roster_events(env: &WowLuaEnv) {
    run(
        env,
        r##"
        roster_events = {}
        local recorder = CreateFrame("Frame")
        for _, event in ipairs({
            "CHARACTER_DELETION_RESULT", "CHARACTER_LIST_RETRIEVING", "UPDATE_SELECTED_CHARACTER",
            "CHARACTER_LIST_UPDATE", "CHARACTER_LIST_RETRIEVAL_RESULT",
        }) do
            recorder:RegisterEvent(event)
        end
        recorder:SetScript("OnEvent", function(_, event, ...)
            local entry = event
            for i = 1, select("#", ...) do
                entry = entry .. ":" .. tostring((select(i, ...)))
            end
            table.insert(roster_events, entry)
        end)
        "##,
    );
}

#[test]
fn classic_deletion_sends_the_result_and_then_retrieves_the_list() {
    test_timeout! {
      common::with_shared_workload(|| {
        let env = boot(ScreenKind::CharacterSelect, |_| {});
        record_roster_events(&env);
        run(&env, "DeleteCharacter(2)");
        check(
            &env,
            "table.concat(roster_events, ' ') == 'CHARACTER_DELETION_RESULT:true:nil \
             CHARACTER_LIST_RETRIEVING UPDATE_SELECTED_CHARACTER:1 CHARACTER_LIST_UPDATE:1 \
             CHARACTER_LIST_RETRIEVAL_RESULT:true'",
        );
        check(&env, "not CharacterSelect.retrievingCharacters");
        check(&env, "not StaticPopup_FindVisible('RETRIEVING_CHARACTER_LIST')");
        assert_no_lua_errors(&env);
      })
    }
}

/// A third roster row, so that a deletion can leave a choice.
fn add_third_character(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    let accounts = &mut state.bnet_friends[0].game_accounts;
    let mut third = accounts[0].clone();
    third.wow_account_guid = "Player-1-000000AA".into();
    third.character_name = "Third".into();
    accounts.push(third);
}

/// The vendor result handler selects the first character before the list
/// arrives, and the list's selection event must not undo that.
#[test]
fn classic_deletion_keeps_the_selection_of_the_result_handler() {
    test_timeout! {
      common::with_shared_workload(|| {
        let env = boot(ScreenKind::CharacterSelect, add_third_character);
        check(&env, "GetNumCharacters() == 3");
        click(&env, "CharSelectCharacterButton3");
        run(&env, "DeleteCharacter(1)");
        check(&env, "GetNumCharacters() == 2 and CharacterSelect.selectedIndex == 1");
        check(&env, "CharSelectCharacterName:GetText() == GetCharacterInfo(1)");
        assert_no_lua_errors(&env);
      })
    }
}

/// The server sends the character limit, so the login screen has none.
#[test]
fn classic_character_creation_needs_a_connected_server() {
    test_timeout! {
      common::with_shared_workload(|| {
        let env = boot(ScreenKind::Login, |_| {});
        check(&env, "not CanCreateCharacter()");
        assert_no_lua_errors(&env);
      })
    }
}

#[test]
fn classic_character_select_without_characters_opens_character_create() {
    test_timeout! {
      common::with_shared_workload(|| {
        let env = boot(ScreenKind::CharacterSelect, empty_roster);
        check(&env, "GetNumCharacters() == 0");
        check(&env, "GlueParent_GetCurrentScreen() == 'charcreate'");
        assert_no_lua_errors(&env);
      })
    }
}

#[test]
fn classic_character_create_adds_the_chosen_character() {
    test_timeout! {
      common::with_shared_workload(|| {
        let env = boot(ScreenKind::CharacterCreate, |_| {});
        check(&env, "GlueParent_GetCurrentScreen() == 'charcreate'");
        create_dwarf_priest(&env);
        check(&env, "GlueParent_GetCurrentScreen() == 'charselect'");
        check(&env, "GetNumCharacters() == 3 and CharacterSelect.selectedIndex == 3");
        check(&env, "GetCharacterInfo(3) == 'Testpriest'");
        check(&env, "select(3, GetCharacterInfo(3)) == 'Dwarf'");
        check(&env, "select(5, GetCharacterInfo(3)) == 'PRIEST'");
        check(&env, "select(9, GetCharacterInfo(3)) == 1");
        check(&env, "not IsCharacterSelfFound(3)");
        assert_no_lua_errors(&env);
      })
    }
}

#[test]
fn classic_character_create_reports_why_it_rejects_a_name() {
    test_timeout! {
      common::with_shared_workload(|| {
        let env = boot(ScreenKind::CharacterCreate, |_| {});
        run(&env, "Codes = {} local f = CreateFrame('Frame') \
            f:RegisterEvent('CHARACTER_CREATION_RESULT') \
            f:SetScript('OnEvent', function(_, _, _, code) table.insert(Codes, code) end)");
        run(&env, "C_CharacterCreation.CreateCharacter('Aaab')");
        run(&env, "C_CharacterCreation.CreateCharacter('lightbringer')");
        check(&env, "table.concat(Codes, ' ') == \
            'CHAR_NAME_THREE_CONSECUTIVE CHAR_CREATE_NAME_IN_USE'");
      })
    }
}

/// Only the Vanilla create screen has the self-found checkbox.
#[cfg(not(feature = "client-mists"))]
#[test]
fn classic_self_found_checkbox_marks_the_created_character() {
    test_timeout! {
      common::with_shared_workload(|| {
        let env = boot(ScreenKind::CharacterCreate, |_| {});
        run(&env, "CharacterCreateSelfFound:SetChecked(true)");
        create_dwarf_priest(&env);
        check(&env, "IsCharacterSelfFound(3) and not IsCharacterSelfFound(1)");
        assert_no_lua_errors(&env);
      })
    }
}

#[test]
fn classic_creation_answers_type_template_and_race_queries() {
    let env = WowLuaEnv::new_for_screen(ScreenKind::CharacterSelect).expect("Glue environment");
    env.set_screen_mode(ScreenKind::CharacterSelect);
    env.exec("C_CharacterCreation.SetCharacterCreateType(Enum.CharacterCreateType.Boost)")
        .expect("set the creation type");
    check(
        &env,
        "C_CharacterCreation.GetCharacterCreateType() == Enum.CharacterCreateType.Boost",
    );
    check(&env, "C_CharacterCreation.GetNumCharacterTemplates() == 0");
    check(
        &env,
        "C_CharacterCreation.IsUsingCharacterTemplate() == false",
    );
    check(
        &env,
        "C_CharacterCreation.IsForcingCharacterTemplate() == false",
    );
    check(
        &env,
        "C_CharacterCreation.GetRaceDataByID(2).fileName == 'Orc'",
    );
    check(&env, "C_CharacterCreation.GetRaceDataByID(999) == nil");
    env.state().borrow_mut().character_create_templates =
        vec![("Raider".to_string(), "Level 60".to_string())];
    check(
        &env,
        "select(2, C_CharacterCreation.GetCharacterTemplateInfo(1)) == 'Level 60'",
    );
}

#[test]
fn classic_character_creation_has_no_function_in_game() {
    let env = WowLuaEnv::new_for_screen(ScreenKind::CharacterCreate).expect("Glue environment");
    env.set_screen_mode(ScreenKind::CharacterCreate);
    check(
        &env,
        "type(C_CharacterCreation.GetSelectedRace) == 'function'",
    );
    env.set_screen_mode(ScreenKind::Game);
    check(&env, "next(C_CharacterCreation or {}) == nil");
}

#[test]
fn classic_character_create_back_returns_to_character_select() {
    test_timeout! {
      common::with_shared_workload(|| {
        let env = boot(ScreenKind::CharacterCreate, |_| {});
        click(&env, "CharCreateBackButton");
        check(&env, "GlueParent_GetCurrentScreen() == 'charselect'");
        check(&env, "CharacterSelect:IsShown() and GetNumCharacters() == 2");
        assert_no_lua_errors(&env);
      })
    }
}

#[test]
fn classic_enter_world_button_requests_the_selected_character() {
    test_timeout! {
      common::with_shared_workload(|| {
        let mut env = boot(ScreenKind::CharacterSelect, |_| {});
        env.set_reload_loader(|_, _| Ok(()));
        check(&env, "CharSelectEnterWorldButton:IsEnabled()");
        click(&env, "CharSelectEnterWorldButton");
        assert_no_lua_errors(&env);
        let entered = env.service_ui_transition(&mut None).expect("service world entry");
        assert!(entered, "the button queues a world entry");
        assert_eq!(env.state().borrow().player.name, "Uther");
      })
    }
}

#[test]
fn classic_character_select_back_disconnects_to_login() {
    test_timeout! {
      common::with_shared_workload(|| {
        let env = boot(ScreenKind::CharacterSelect, |_| {});
        click(&env, "CharacterSelectBackButton");
        check(&env, "GlueParent_GetCurrentScreen() == 'login'");
        check(&env, "not IsConnectedToServer()");
        assert_no_lua_errors(&env);
      })
    }
}

/// Open the vendor realm list with the character-select button.
fn change_realm(env: &WowLuaEnv) {
    check(
        env,
        "CharSelectChangeRealmButton:IsVisible() and CharSelectChangeRealmButton:IsEnabled()",
    );
    click(env, "CharSelectChangeRealmButton");
    check(
        env,
        "GlueParent_GetCurrentScreen() == 'realmlist' and RealmListUI:IsShown()",
    );
}

fn check_back_on_character_select(env: &WowLuaEnv) {
    check(
        env,
        "GlueParent_GetCurrentScreen() == 'charselect' and CharacterSelect:IsShown()",
    );
    check(
        env,
        "not RealmListUI:IsShown() and not select(4, C_Login.GetState())",
    );
    check(
        env,
        "GetServerName() == 'SimRealm' and GetNumCharacters() == 2",
    );
}

#[test]
fn classic_change_realm_lists_the_realm_and_selecting_it_returns() {
    test_timeout! {
      common::with_shared_workload(|| {
        let env = boot(ScreenKind::CharacterSelect, |_| {});
        change_realm(&env);
        check(&env, "RealmListScrollFrameButton1:IsShown()");
        check(&env, "RealmListScrollFrameButton1:GetText() == 'SimRealm'");
        check(&env, "RealmListScrollFrameButton1.PlayerCount:GetText() == '(2)'");
        check(&env, "not RealmListScrollFrameButton2:IsShown()");
        check(&env, "RealmList.selectedRealm == 1 and RealmListOkButton:IsEnabled()");
        click(&env, "RealmListScrollFrameButton1");
        click(&env, "RealmListOkButton");
        check_back_on_character_select(&env);
        assert_no_lua_errors(&env);
      })
    }
}

#[test]
fn classic_change_realm_cancel_and_close_buttons_close_the_list() {
    test_timeout! {
      common::with_shared_workload(|| {
        let env = boot(ScreenKind::CharacterSelect, |_| {});
        for button in ["RealmListCancelButton", "RealmListCloseButton"] {
            change_realm(&env);
            click(&env, button);
            check_back_on_character_select(&env);
        }
        assert_no_lua_errors(&env);
      })
    }
}

/// The stock popup asks for the last expansion seen and stores a newer one.
#[test]
fn classic_upgrade_popup_records_the_expansion_when_it_closes() {
    test_timeout! {
      common::with_shared_workload(|| {
        let env = boot(ScreenKind::CharacterSelect, |_| {});
        let close = |expansion: i32, trial: bool| {
            run(&env, &format!(
                "UpgradePopupFrame.data = {{expansion = {expansion}, isExpansionTrial = {trial}}}
                UpgradePopupFrame:Show()
                assert(UpgradePopupFrame:IsVisible())
                UpgradePopupFrame:OnCloseClick()"
            ));
        };
        let seen = |upgrade: i32, trial: i32| check(&env, &format!(
            "tonumber(GetCVar('seenCharacterUpgradePopup')) == {upgrade}
            and tonumber(GetCVar('seenExpansionTrialPopup')) == {trial}"
        ));
        close(7, false);
        seen(7, 6);
        close(8, true);
        seen(7, 8);
        close(5, false);
        seen(7, 8);
        assert_no_lua_errors(&env);
      })
    }
}

#[test]
fn classic_clients_never_ask_for_the_boost_control_popup() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    check(
        &env,
        "C_CharacterServicesPublic.ShouldSeeControlPopup() == false",
    );
    env.state().borrow_mut().bnet_friends.clear();
    check(
        &env,
        "C_CharacterServicesPublic.ShouldSeeControlPopup() == false",
    );
}

/// The rows of the stock `MOVIE_LIST` keep their movies in `movieIDs`, and the stock
/// `CinematicsFrame.lua` walks the row itself, so every movie counts as complete. Era and
/// Anniversary have one row, and the stock `GlueParent_ShowCinematicsScreen` opens no window for it.
#[cfg(feature = "client-mists")]
#[test]
fn a_cinematic_button_plays_its_movie_without_a_download() {
    let env = boot(ScreenKind::Login, empty_roster);
    run(
        &env,
        "A_Admin.SetMovieDownloadProgress(1, false, 20, 100)
        GlueParent_ShowCinematicsScreen()",
    );
    let movie = (1, 0); // The start of movie 1 succeeds.
    env.state()
        .borrow_mut()
        .movie_playback
        .start_results
        .extend([movie]);
    check(&env, "CinematicsButton1.PlayButton:IsVisible()");
    check(&env, "not CinematicsButton1.DownloadIcon:IsShown()");
    click(&env, "CinematicsButton1");
    check(&env, "MovieFrame:IsShown() and MovieFrame.version == 1");
    assert_no_lua_errors(&env);
}

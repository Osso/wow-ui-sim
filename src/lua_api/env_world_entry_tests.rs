//! Engine host-policy tests, not native lifecycle/event-order conformance tests.

use super::WowLuaEnv;
use crate::c_api::c_login::character_roster::CharacterSlot;
use crate::screen::ScreenKind;
use std::cell::Cell;
use std::rc::Rc;

fn selected_glue_env() -> (tempfile::TempDir, WowLuaEnv) {
    let session = tempfile::tempdir().unwrap();
    let env = WowLuaEnv::with_session_wtf_path(session.path().to_path_buf()).unwrap();
    env.set_screen_mode(ScreenKind::Login);
    let mut account = env.state().borrow().bnet_friends[0].game_accounts[0].clone();
    account.character_name = "Roster".into();
    account.surname = "Family".into();
    account.realm_name = "Roster Realm".into();
    account.class_id = 8;
    account.race_name = "Gnome".into();
    account.character_level = 42;
    env.state().borrow_mut().glue_login.characters = vec![CharacterSlot::from(account)];
    env.exec("SelectCharacter(1)").unwrap();
    (session, env)
}

#[test]
fn host_world_entry_reuses_owner_loader_with_selected_identity() {
    let (_session, mut env) = selected_glue_env();
    let loads = Rc::new(Cell::new(0));
    let loaded = Rc::clone(&loads);
    env.set_reload_loader(move |env, _| {
        loaded.set(loaded.get() + 1);
        assert_eq!(env.state().borrow().screen_kind, ScreenKind::Game);
        assert!(env.has_host_world_entry_identity());
        assert!(!env.is_initial_bootstrap());
        assert_eq!(env.state().borrow().player.name, "Roster");
        assert_eq!(
            env.state().borrow().player.surname.as_deref(),
            Some("Family")
        );
        assert_eq!(
            env.state().borrow().player.realm_name.as_deref(),
            Some("Roster Realm")
        );
        env.exec("HostBootstrapPlayerName = UnitName('player')")
    });
    let errors_before = env.state().borrow().lua_errors.len();
    env.exec("EnterWorld()").unwrap();
    // Deferral until the mutable owner boundary is simulator scheduling policy.
    assert_eq!(loads.get(), 0);
    assert!(env.service_ui_transition(&mut None).unwrap());
    assert_eq!(loads.get(), 1);
    assert_eq!(
        env.eval::<String>("return HostBootstrapPlayerName")
            .unwrap(),
        "Roster"
    );
    assert_eq!(env.state().borrow().player.level, 42);
    assert_eq!(env.state().borrow().lua_errors.len(), errors_before);
    assert!(!env.service_ui_transition(&mut None).unwrap());
}

#[test]
fn missing_host_loader_preserves_request_without_changing_the_ui() {
    let (_session, mut env) = selected_glue_env();
    env.exec("EnterWorld()").unwrap();
    let error = env.service_ui_transition(&mut None).unwrap_err();
    assert_eq!(
        error.to_string(),
        "host world entry requires a startup loader"
    );
    assert_eq!(env.state().borrow().screen_kind, ScreenKind::Login);
    assert!(env.is_ui_environment_usable());
    assert!(!env.has_host_world_entry_identity());
    env.set_reload_loader(|_, _| Ok(()));
    assert!(env.service_ui_transition(&mut None).unwrap());
    assert_eq!(env.state().borrow().player.name, "Roster");
}

#[test]
fn failed_host_bootstrap_marks_the_environment_incomplete() {
    let (_session, mut env) = selected_glue_env();
    env.set_reload_loader(|_, _| Err(crate::Error::Other("host fixture failure".into())));
    env.exec("EnterWorld()").unwrap();
    assert!(env.service_ui_transition(&mut None).is_err());
    assert!(!env.is_ui_environment_usable());
}

/// Queueing and one request per owner boundary are host policy, not native cadence.
fn queue_two_host_entries(env: &WowLuaEnv) {
    env.exec("EnterWorld()").unwrap();
    env.state().borrow_mut().glue_login.characters[0]
        .record
        .as_mut()
        .unwrap()
        .account
        .character_name = "Second Roster".into();
    env.exec("EnterWorld()").unwrap();
    // Later source mutation must not alter either accepted snapshot.
    env.state().borrow_mut().glue_login.characters.clear();
}

/// The host intentionally installs Game APIs before the shared loader runs.
/// This does not establish native Glue VM lifetime or native API absence.
fn assert_host_game_registration(env: &WowLuaEnv, expected_name: &str) {
    assert_eq!(env.state().borrow().screen_kind, ScreenKind::Game);
    assert!(env.has_host_world_entry_identity());
    assert!(!env.is_initial_bootstrap());
    assert!(
        env.eval::<bool>(
            "return InGlue() == false and EnterWorld == nil and type(UnitName) == 'function'"
        )
        .unwrap()
    );
    assert_eq!(
        env.eval::<String>("return UnitName('player')").unwrap(),
        expected_name
    );
    assert_eq!(env.state().borrow().player.level, 42);
    let (class, race, level): (String, String, i32) = env
        .eval("return (select(2, UnitClass('player'))), (select(2, UnitRace('player'))), UnitLevel('player')")
        .unwrap();
    assert_eq!(
        (class.as_str(), race.as_str(), level),
        ("MAGE", "Gnome", 42)
    );
}

#[test]
fn host_queue_services_two_owned_records_at_separate_owner_boundaries() {
    let (_session, mut env) = selected_glue_env();
    let loads = Rc::new(Cell::new(0));
    let loaded = Rc::clone(&loads);
    env.set_reload_loader(move |env, _| {
        let expected = match loaded.get() {
            0 => "Roster",
            1 => "Second Roster",
            _ => panic!("unexpected extra host bootstrap"),
        };
        assert_host_game_registration(env, expected);
        loaded.set(loaded.get() + 1);
        Ok(())
    });
    queue_two_host_entries(&env);
    assert_eq!(loads.get(), 0);
    assert!(env.service_ui_transition(&mut None).unwrap());
    assert_eq!(loads.get(), 1);
    assert_eq!(env.state().borrow().player.name, "Roster");
    assert!(env.service_ui_transition(&mut None).unwrap());
    assert_eq!(loads.get(), 2);
    assert_eq!(env.state().borrow().player.name, "Second Roster");
    assert!(env.is_ui_environment_usable());
    assert!(!env.service_ui_transition(&mut None).unwrap());
    assert_eq!(loads.get(), 2);
}

#[test]
fn second_queued_host_entry_recovers_from_first_loader_failure() {
    let (_session, mut env) = selected_glue_env();
    let attempts = Rc::new(Cell::new(0));
    let attempted = Rc::clone(&attempts);
    env.set_reload_loader(move |env, _| {
        let attempt = attempted.get();
        attempted.set(attempt + 1);
        match attempt {
            0 => {
                assert_host_game_registration(env, "Roster");
                env.exec("FailedHostVmSentinel = true")?;
                Err(crate::Error::Other("first host bootstrap failed".into()))
            }
            1 => {
                assert_host_game_registration(env, "Second Roster");
                env.exec("assert(FailedHostVmSentinel == nil)")
            }
            _ => panic!("unexpected extra host bootstrap"),
        }
    });
    queue_two_host_entries(&env);
    let error = env.service_ui_transition(&mut None).unwrap_err();
    assert_eq!(error.to_string(), "first host bootstrap failed");
    assert_eq!(attempts.get(), 1);
    assert!(!env.is_ui_environment_usable());
    assert!(env.service_ui_transition(&mut None).unwrap());
    assert_eq!(attempts.get(), 2);
    assert!(env.is_ui_environment_usable());
    assert_eq!(env.state().borrow().player.name, "Second Roster");
    assert!(!env.service_ui_transition(&mut None).unwrap());
}

#[test]
fn host_world_entry_takes_priority_and_retires_a_simultaneous_reload_request() {
    let (_session, mut env) = selected_glue_env();
    let loads = Rc::new(Cell::new(0));
    let loaded = Rc::clone(&loads);
    env.set_reload_loader(move |env, _| {
        assert_host_game_registration(env, "Roster");
        assert!(!env.state().borrow().ui_reload_requested);
        assert!(!env.state().borrow().ui_reloaded);
        loaded.set(loaded.get() + 1);
        Ok(())
    });
    env.exec("ReloadUI(); EnterWorld()").unwrap();
    assert!(env.state().borrow().ui_reload_requested);
    // Explicit host arbitration: world entry replaces the old UI and retires
    // its pending reload, rather than reconstructing Game twice. Not native proof.
    assert!(env.service_ui_transition(&mut None).unwrap());
    assert_eq!(loads.get(), 1);
    assert!(env.is_ui_environment_usable());
    assert!(!env.service_ui_transition(&mut None).unwrap());
    assert_eq!(loads.get(), 1);
}

/// The account lines of a `bindings-cache.wtf`, imported at the login screen.
fn import_saved_lines(env: &WowLuaEnv, lines: &str) {
    let entries = crate::keybinding_cache::parse_bindings_cache(lines);
    crate::keybinding_cache::apply_bindings_cache(
        &mut env.state().borrow_mut().keybindings,
        &entries,
    );
}

/// The Game UI of the fixture: one addon that declares MYACTION with ALT-F9.
fn declare_my_action(env: &WowLuaEnv) -> crate::Result<()> {
    let directory = tempfile::tempdir().unwrap();
    let toc = directory.path().join("DeclaredBindings.toc");
    std::fs::write(
        directory.path().join("Bindings.xml"),
        r#"<Bindings><Binding name="MYACTION" default="ALT-F9">return</Binding></Bindings>"#,
    )
    .unwrap();
    std::fs::write(&toc, "## AllowLoad: 1\nBindings.xml\n").unwrap();
    crate::loader::load_addon(&env.loader_env(), &toc).unwrap();
    Ok(())
}

/// The keys of MYACTION after a login-screen start with `lines`: at world entry
/// and after a `ReloadUI()`.
fn keys_at_world_entry_and_after_reload(lines: &str) -> [String; 2] {
    let (_session, mut env) = selected_glue_env();
    import_saved_lines(&env, lines);
    env.set_reload_loader(|env, _| declare_my_action(env));
    ["EnterWorld()", "ReloadUI()"].map(|transition| {
        env.exec(transition).unwrap();
        assert!(env.service_ui_transition(&mut None).unwrap());
        env.eval("return table.concat({GetBindingKey('MYACTION')}, ' ')")
            .unwrap()
    })
}

/// Answer 189 (INFERRED from the VERIFIED load order, Retail and Mists): a key that
/// the saved set omits is not unbound. The saved key has no default record.
#[test]
fn a_saved_second_key_joins_the_xml_default() {
    assert_eq!(
        keys_at_world_entry_and_after_reload("bind CTRL-F10 MYACTION\n"),
        ["ALT-F9 CTRL-F10", "ALT-F9 CTRL-F10"]
    );
}

#[test]
fn a_saved_none_removes_the_xml_default() {
    assert_eq!(
        keys_at_world_entry_and_after_reload("bind ALT-F9 NONE\nbind F10 MYACTION\n"),
        ["F10", "F10"]
    );
}

/// The Game UI of the logout tests saves the events that it hears to `EventLog`.
fn log_logout_events(env: &WowLuaEnv) -> crate::Result<()> {
    env.exec(
        r#"
        EventLog = {}
        local observer = CreateFrame('Frame')
        observer:RegisterEvent('PLAYER_CAMPING')
        observer:RegisterEvent('LOGOUT_CANCEL')
        observer:RegisterEvent('UI_ERROR_MESSAGE')
        observer:SetScript('OnEvent', function(_, event) table.insert(EventLog, event) end)
    "#,
    )
}

fn heard_events(env: &WowLuaEnv) -> String {
    env.eval("return table.concat(EventLog, ',')").unwrap()
}

/// `selected_glue_env` with a second character, which is in the world.
fn second_character_in_world() -> (tempfile::TempDir, WowLuaEnv) {
    let (session, mut env) = selected_glue_env();
    {
        let mut state = env.state().borrow_mut();
        let mut second = state.glue_login.characters[0].clone();
        let record = second.record.as_mut().unwrap();
        record.account.character_name = "Second".into();
        record.account.wow_account_guid = "Player-1-00000002".into();
        second.character_id = "Player-1-00000002".into();
        state.glue_login.characters.push(second);
    }
    env.set_reload_loader(|env, _| {
        let screen = env.state().borrow().screen_kind;
        env.set_screen_mode(screen);
        let in_game = screen == ScreenKind::Game;
        env.state().borrow_mut().in_world = in_game;
        env.state().borrow_mut().is_logged_in = in_game;
        log_logout_events(env)
    });
    env.exec("SelectCharacter(2); EnterWorld()").unwrap();
    assert!(env.service_ui_transition(&mut None).unwrap());
    (session, env)
}

#[test]
fn a_rested_logout_returns_to_the_list_and_another_character_can_enter() {
    let (_session, mut env) = second_character_in_world();
    assert_eq!(player_guid(&env), "Player-1-00000002");
    env.exec("A_Admin.SetResting(true)").unwrap();
    env.state().borrow_mut().select_player_level(43);
    env.exec("Logout()").unwrap();
    assert!(!env.service_ui_transition(&mut None).unwrap());
    env.fire_on_update(0.1).unwrap();
    assert!(env.state().borrow().is_logged_in);
    assert_eq!(heard_events(&env), "");
    assert!(env.service_ui_transition(&mut None).unwrap());
    {
        let state = env.state().borrow();
        assert_eq!(state.screen_kind, ScreenKind::CharacterSelect);
        assert!(!state.is_logged_in && !state.in_world);
        let levels = state.glue_login.characters.iter();
        let levels: Vec<_> = levels
            .map(|slot| slot.record.as_ref().unwrap().account.character_level)
            .collect();
        assert_eq!(levels, [42, 43]);
        assert_eq!(state.glue_login.saved_character_index, Some(1));
    }
    assert!(!env.service_ui_transition(&mut None).unwrap());
    env.exec("SelectCharacter(1); EnterWorld()").unwrap();
    assert!(env.service_ui_transition(&mut None).unwrap());
    assert_eq!(env.state().borrow().player.name, "Roster");
    assert_eq!(env.state().borrow().player.level, 42);
    assert_eq!(player_guid(&env), "Player-1-00000001");
}

/// The GUID of the player, which must also lead back to the player.
fn player_guid(env: &WowLuaEnv) -> String {
    env.eval(
        "local guid = UnitGUID('player')
         assert(UnitTokenFromGUID(guid) == 'player')
         assert(select(6, GetPlayerInfoByGUID(guid)) == UnitName('player'))
         return guid",
    )
    .unwrap()
}

#[test]
fn a_direct_start_has_the_player_in_the_list_and_no_friend_with_its_guid() {
    let env = WowLuaEnv::new().unwrap();
    let mut state = env.state().borrow_mut();
    state.populate_shipped_scenario();
    let characters = state.glue_login.characters.iter();
    let listed: Vec<_> = characters.map(|slot| slot.character_id.as_str()).collect();
    assert_eq!(listed, [&state.player.guid, "Player-1-00000002"]);
    let accounts = state.bnet_friends.iter();
    let mut accounts = accounts.flat_map(|friend| &friend.game_accounts);
    assert!(accounts.all(|account| !listed.contains(&account.player_guid.as_str())));
}

#[test]
fn an_accepted_logout_waits_and_a_completed_one_cannot_be_cancelled() {
    let (_session, mut env) = second_character_in_world();
    env.exec("A_Admin.SetResting(false); Logout(); Logout()")
        .unwrap();
    assert_eq!(heard_events(&env), "", "the server answers later");
    env.fire_on_update(0.5).unwrap();
    env.fire_on_update(19.0).unwrap();
    assert_eq!(heard_events(&env), "PLAYER_CAMPING");
    assert!(!env.service_ui_transition(&mut None).unwrap());
    env.fire_on_update(0.5).unwrap();
    env.exec("CancelLogout()").unwrap();
    assert!(env.service_ui_transition(&mut None).unwrap());
    assert_eq!(
        env.state().borrow().screen_kind,
        ScreenKind::CharacterSelect
    );
}

/// VERIFIED (answer 641): `LOGOUT_CANCEL` comes for an abort of the server only.
#[test]
fn only_an_abort_of_the_server_sends_logout_cancel() {
    let (_session, mut env) = second_character_in_world();
    env.exec("A_Admin.SetResting(false); Logout()").unwrap();
    env.fire_on_update(1.0).unwrap();
    env.exec("CancelLogout()").unwrap();
    env.fire_on_update(30.0).unwrap();
    assert_eq!(heard_events(&env), "PLAYER_CAMPING");

    env.exec("EventLog = {}; Logout()").unwrap();
    env.fire_on_update(1.0).unwrap();
    env.state().borrow_mut().player.movement.moving = true;
    env.fire_on_update(1.0).unwrap();
    env.fire_on_update(30.0).unwrap();
    assert_eq!(heard_events(&env), "PLAYER_CAMPING,LOGOUT_CANCEL");
    assert!(!env.service_ui_transition(&mut None).unwrap());
}

#[test]
fn combat_refuses_a_logout() {
    let (_session, mut env) = second_character_in_world();
    env.exec("Logout()").unwrap();
    env.state().borrow_mut().player.in_combat = true;
    env.fire_on_update(1.0).unwrap();
    env.fire_on_update(30.0).unwrap();
    assert_eq!(heard_events(&env), "UI_ERROR_MESSAGE");
    assert!(!env.service_ui_transition(&mut None).unwrap());
}

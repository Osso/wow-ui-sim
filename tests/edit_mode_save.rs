//! Edit Mode changes between sessions: docs/specs/edit-mode-save.md.

#![cfg(not(feature = "client-wrath"))]

use std::path::{Path, PathBuf};

use wow_ui_sim::edit_mode_store::EditModeStorage;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::saved_variables::{SavedVariablesManager, WtfConfig};

const FIRST_SAVED: &str = "Enum.EditModePresetLayoutsMeta.NumValues + 1";
const SAVE_LUA: &str = r#"
    GRID_SPACING = 1
    function SaveNamed(...)
        local layouts = {}
        for _, name in ipairs({ ... }) do
            table.insert(layouts, {
                layoutName = name,
                layoutType = Enum.EditModeLayoutType.Account,
                systems = {},
            })
        end
        C_EditMode.SaveLayouts({ layouts = layouts })
    end
    -- The calls of EditModeManagerFrame for the saved layout `index`.
    function AddAccountLayout(index, name)
        local info = C_EditMode.GetLayouts()
        table.insert(info.layouts, index, {
            layoutName = name,
            layoutType = Enum.EditModeLayoutType.Account,
            systems = {},
        })
        C_EditMode.SaveLayouts(info)
        C_EditMode.OnLayoutAdded(Enum.EditModePresetLayoutsMeta.NumValues + index, false, false)
    end
    function DeleteLayout(index)
        local info = C_EditMode.GetLayouts()
        table.remove(info.layouts, index)
        C_EditMode.SaveLayouts(info)
        C_EditMode.OnLayoutDeleted(Enum.EditModePresetLayoutsMeta.NumValues + index)
    end
"#;

struct Session {
    env: WowLuaEnv,
    manager: Option<SavedVariablesManager>,
}

impl Session {
    fn start(root: &Path, storage: EditModeStorage) -> Self {
        let env = WowLuaEnv::new().expect("create Lua environment");
        env.state().borrow_mut().player.active_spec_index = 1;
        let mut manager = SavedVariablesManager::with_storage_dir(root.join("saved"));
        manager.set_wtf_config(wtf_config(root));
        manager.set_edit_mode_storage(storage);
        env.loader_env()
            .with_state(|state| manager.load_edit_mode_cache(state))
            .expect("load the Edit Mode state");
        env.exec(SAVE_LUA).expect("define the save helper");
        Self {
            env,
            manager: Some(manager),
        }
    }

    fn run(&self, code: &str) {
        self.env.exec(code).expect("run Edit Mode calls");
    }

    /// Layout names, then the active index relative to the last preset.
    fn layouts(&self) -> String {
        self.env
            .eval(
                "local info = C_EditMode.GetLayouts() local names = {} \
                 for _, layout in ipairs(info.layouts) do table.insert(names, layout.layoutName) end \
                 return table.concat(names, ',') .. ':' .. \
                 (info.activeLayout - Enum.EditModePresetLayoutsMeta.NumValues)",
            )
            .expect("read the layouts")
    }

    fn grid_spacing(&self) -> f64 {
        self.env
            .eval(
                "for _, row in ipairs(C_EditMode.GetAccountSettings()) do \
                 if row.setting == GRID_SPACING then return row.value end end",
            )
            .expect("read the grid spacing")
    }

    fn close(mut self) {
        self.env
            .finalize_session(&mut self.manager)
            .expect("close the session");
    }
}

fn wtf_config(root: &Path) -> WtfConfig {
    WtfConfig::new(root.join("WTF"), "Account", "Realm", "Hero")
}

/// A character file of the client with these mouse and keyboard slots.
fn character_file(slots: &str) -> String {
    if cfg!(any(feature = "client-ptr", feature = "client-wowforever")) {
        format!("5 {slots} -1 -1 -1 -1 -1\0")
    } else {
        format!("2 {slots}\0")
    }
}

/// The same file with the Character layout `Hero`.
fn character_file_with_layout(slots: &str) -> String {
    let style = if cfg!(any(feature = "client-ptr", feature = "client-wowforever")) {
        "0 "
    } else {
        ""
    };
    let file = character_file(slots);
    format!("{} 4 Hero {style}0\0", file.trim_end_matches('\0'))
}

fn preset_count(root: &Path) -> i32 {
    Session::start(root, EditModeStorage::Off)
        .env
        .eval("return Enum.EditModePresetLayoutsMeta.NumValues")
        .expect("read the preset count")
}

fn write_wtf(root: &Path, account: &str, character: &str) {
    let config = wtf_config(root);
    let path = config.edit_mode_character_cache_file();
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, character).unwrap();
    std::fs::write(config.edit_mode_account_cache_file(), account).unwrap();
}

fn copies(root: &Path) -> (PathBuf, PathBuf) {
    let profile = wow_ui_sim::client_profile::ACTIVE.cache_subdir();
    let account = root.join("saved/EditMode").join(profile).join("Account");
    (
        account.join("account.json"),
        account.join("Realm/Hero.json"),
    )
}

fn assert_no_copies(root: &Path) {
    assert!(!root.join("saved/EditMode").exists());
}

#[test]
fn changes_survive_a_restart_and_win_over_a_newer_wtf_file() {
    let root = tempfile::tempdir().unwrap();
    let session = Session::start(root.path(), EditModeStorage::ReadWrite);
    session.run(&format!(
        "SaveNamed('A', 'B') C_EditMode.SetActiveLayout({FIRST_SAVED} + 1) \
         C_EditMode.SetAccountSetting(GRID_SPACING, 40)"
    ));
    assert_no_copies(root.path());
    session.close();
    let (account, character) = copies(root.path());
    assert!(account.is_file() && character.is_file());

    write_wtf(root.path(), "2 0 5 Newer 0\0", &character_file("0 0 0 0 0"));
    let session = Session::start(root.path(), EditModeStorage::ReadWrite);
    assert_eq!(session.layouts(), "A,B:2");
    assert_eq!(session.grid_spacing(), 40.0);
}

#[test]
fn leaving_edit_mode_saves() {
    let root = tempfile::tempdir().unwrap();
    let session = Session::start(root.path(), EditModeStorage::ReadWrite);
    session.run("SaveNamed('A') C_EditMode.OnEditModeExit()");
    drop(session);
    let session = Session::start(root.path(), EditModeStorage::ReadOnly);
    assert!(session.layouts().starts_with("A:"));
}

#[test]
fn a_session_without_changes_creates_no_file() {
    let root = tempfile::tempdir().unwrap();
    write_wtf(root.path(), "2 0 1 A 0\0", &character_file("1 -1 -1 -1 -1"));
    let session = Session::start(root.path(), EditModeStorage::ReadWrite);
    session.run(
        "C_EditMode.GetAccountSettings() C_EditMode.SetActiveLayout(2) \
         C_EditMode.SaveLayouts(C_EditMode.GetLayouts()) C_EditMode.OnEditModeExit()",
    );
    session.close();
    assert_no_copies(root.path());
}

#[test]
fn a_deleted_layout_stays_deleted_and_unset_slots_stay_unset() {
    let root = tempfile::tempdir().unwrap();
    let presets = preset_count(root.path());
    write_wtf(
        root.path(),
        "2 0 1 A 0 1 B 0\0",
        &character_file(&format!("{presets} -1 -1 -1 -1")),
    );
    let session = Session::start(root.path(), EditModeStorage::ReadWrite);
    assert_eq!(session.layouts(), "A,B:1");
    session.run(&format!(
        "SaveNamed('B') C_EditMode.OnLayoutDeleted({FIRST_SAVED})"
    ));
    session.close();

    let character = std::fs::read(copies(root.path()).1).unwrap();
    let character: serde_json::Value = serde_json::from_slice(&character).unwrap();
    assert_eq!(character["slots"], serde_json::json!([0, -1, -1, -1, -1]));
    let session = Session::start(root.path(), EditModeStorage::ReadWrite);
    assert_eq!(session.layouts(), format!("B:{}", 1 - presets));
}

/// The slot of the character part is an index into the account list.
#[test]
fn a_failed_account_write_keeps_the_character_part() {
    let root = tempfile::tempdir().unwrap();
    let selected = preset_count(root.path()) + 1;
    let character = character_file(&format!("{selected} -1 -1 -1 -1"));
    write_wtf(root.path(), "2 0 1 A 0 1 B 0\0", &character);
    let session = Session::start(root.path(), EditModeStorage::ReadWrite);
    assert_eq!(session.layouts(), "A,B:2");
    let (account, _) = copies(root.path());
    std::fs::create_dir_all(&account).unwrap();
    session.run("DeleteLayout(1)");
    session.close();
    std::fs::remove_dir(&account).unwrap();
    let session = Session::start(root.path(), EditModeStorage::ReadWrite);
    assert_eq!(session.layouts(), "A,B:2");
}

/// Item 70: `GetLayouts` returns Hero, so Blizzard's manager sends it back.
#[test]
fn character_layouts_and_their_slot_survive_account_changes() {
    let root = tempfile::tempdir().unwrap();
    let hero = preset_count(root.path()) + 2;
    let character = character_file_with_layout(&format!("{hero} -1 -1 -1 -1"));
    write_wtf(root.path(), "2 0 1 A 0 1 B 0\0", &character);
    for (change, expected) in [
        ("", "A,B,Hero:3"),
        ("AddAccountLayout(3, 'New')", "A,B,New,Hero:4"),
        ("DeleteLayout(1)", "B,New,Hero:3"),
        ("DeleteLayout(3)", "B,New:DEFAULT"),
    ] {
        let session = Session::start(root.path(), EditModeStorage::ReadWrite);
        session.run(change);
        session.close();
        let session = Session::start(root.path(), EditModeStorage::ReadOnly);
        let first_preset = format!("{}", 3 - hero);
        let expected = expected.replace("DEFAULT", &first_preset);
        assert_eq!(session.layouts(), expected, "{change}");
    }
}

/// VERIFIED (item 70b): the client writes neither file with game rule 14 active.
#[test]
fn an_active_rule_14_saves_nothing() {
    let root = tempfile::tempdir().unwrap();
    let session = Session::start(root.path(), EditModeStorage::ReadWrite);
    session.run(
        "A_Admin.SetGameRule('CharacterlessLogin', 1) SaveNamed('A') \
         C_EditMode.SetActiveLayout(2) C_EditMode.OnEditModeExit()",
    );
    session.close();
    assert_no_copies(root.path());
}

#[test]
fn an_unreadable_copy_is_kept_and_does_not_stop_the_exit() {
    let root = tempfile::tempdir().unwrap();
    write_wtf(root.path(), "2 0 1 A 0\0", &character_file("0 0 0 0 0"));
    let (account, character) = copies(root.path());
    std::fs::create_dir_all(account.parent().unwrap()).unwrap();
    std::fs::write(&account, b"{ not a copy").unwrap();
    let session = Session::start(root.path(), EditModeStorage::ReadWrite);
    assert!(session.layouts().starts_with("A:"), "the import is used");
    session.run("SaveNamed('A', 'B') C_EditMode.SetActiveLayout(2)");
    session.close();
    assert_eq!(std::fs::read(&account).unwrap(), b"{ not a copy");
    assert!(!character.exists(), "its slots need the account layouts");
}

/// Changes one setting and one selection, which belong to different files.
fn change_both_parts(session: &Session, layout: i32) {
    session.run(&format!(
        "C_EditMode.SetAccountSetting(GRID_SPACING, 40) C_EditMode.SetActiveLayout({layout})"
    ));
}

#[test]
fn a_failed_import_blocks_its_part_and_a_failed_account_import_both() {
    let intact_character = character_file("0 0 0 0 0");
    let intact = ("2 0 1 A 0 1 B 0\0", intact_character.as_str());
    for (account, character) in [("9 0\0", intact.1), (intact.0, "0 0\0")] {
        let root = tempfile::tempdir().unwrap();
        write_wtf(root.path(), account, character);
        let session = Session::start(root.path(), EditModeStorage::ReadWrite);
        change_both_parts(&session, 2);
        session.close();
        let (account_copy, character_copy) = copies(root.path());
        assert_eq!(account_copy.exists(), account == intact.0, "{account}");
        assert!(!character_copy.exists(), "{character}");

        write_wtf(root.path(), intact.0, intact.1);
        let session = Session::start(root.path(), EditModeStorage::ReadWrite);
        assert!(session.layouts().starts_with("A,B:"), "no copy hides them");
    }
}

#[test]
fn an_account_read_error_keeps_the_character_import_and_saves_nothing() {
    let root = tempfile::tempdir().unwrap();
    write_wtf(root.path(), "", &character_file("1 1 1 1 1"));
    let account = wtf_config(root.path()).edit_mode_account_cache_file();
    std::fs::remove_file(&account).unwrap();
    std::fs::create_dir(&account).unwrap();
    let session = Session::start(root.path(), EditModeStorage::ReadWrite);
    session.run("assert(C_EditMode.GetLayouts().activeLayout == 2)");
    change_both_parts(&session, 1);
    session.close();
    assert_no_copies(root.path());
}

#[test]
fn a_readable_copy_is_saved_again_after_a_failed_import() {
    let root = tempfile::tempdir().unwrap();
    let session = Session::start(root.path(), EditModeStorage::ReadWrite);
    session.run("SaveNamed('A')");
    session.close();
    write_wtf(root.path(), "9 0\0", "0 0\0");
    let session = Session::start(root.path(), EditModeStorage::ReadWrite);
    session.run("SaveNamed('A', 'B')");
    session.close();
    let session = Session::start(root.path(), EditModeStorage::ReadWrite);
    assert!(session.layouts().starts_with("A,B:"));
}

#[test]
fn a_close_after_a_failed_reload_saves() {
    let root = tempfile::tempdir().unwrap();
    let mut session = Session::start(root.path(), EditModeStorage::ReadWrite);
    session.run("SaveNamed('A') ReloadUI()");
    session
        .env
        .set_reload_loader(|_, _| Err(wow_ui_sim::Error::Other("the reload fails".to_owned())));
    let Session { env, manager } = &mut session;
    assert!(env.service_reload(manager).is_err());
    assert_no_copies(root.path());
    assert!(env.finalize_session(manager).is_err());
    let session = Session::start(root.path(), EditModeStorage::ReadOnly);
    assert!(session.layouts().starts_with("A:"));
}

#[test]
fn only_a_writing_session_saves_and_only_enabled_storage_reads() {
    let root = tempfile::tempdir().unwrap();
    for storage in [EditModeStorage::Off, EditModeStorage::ReadOnly] {
        let session = Session::start(root.path(), storage);
        session.run("SaveNamed('A') C_EditMode.OnEditModeExit()");
        session.close();
        assert_no_copies(root.path());
    }
    let session = Session::start(root.path(), EditModeStorage::ReadWrite);
    session.run("SaveNamed('A')");
    session.close();
    for (storage, expected) in [
        (EditModeStorage::Off, ":"),
        (EditModeStorage::ReadOnly, "A:"),
    ] {
        let session = Session::start(root.path(), storage);
        assert!(session.layouts().starts_with(expected), "{storage:?}");
    }
}

#[test]
fn startup_reconciliation_is_no_change_but_a_later_change_is_saved() {
    let root = tempfile::tempdir().unwrap();
    let hero = preset_count(root.path()) + 1;
    let character = character_file_with_layout(&format!("{hero} -1 -1 -1 -1"));
    write_wtf(root.path(), "2 0 3 Old 0\0", &character);
    let start = || {
        let session = Session::start(root.path(), EditModeStorage::ReadWrite);
        session.run(
            "local listener = CreateFrame('Frame') \
             listener:RegisterEvent('EDIT_MODE_LAYOUTS_UPDATED') \
             listener:SetScript('OnEvent', function(_, _, info, reconcile) \
                 if not reconcile then return end \
                 info.layouts[1].layoutName = 'Reconciled' \
                 C_EditMode.SaveLayouts(info) end)",
        );
        session
            .env
            .fire_edit_mode_layouts_updated()
            .expect("publish the first layout event");
        assert_eq!(session.layouts(), "Reconciled,Hero:2");
        session
    };
    start().close();
    assert_no_copies(root.path());

    let session = start();
    session.run("AddAccountLayout(2, 'New')");
    session.close();
    let session = Session::start(root.path(), EditModeStorage::ReadOnly);
    assert_eq!(session.layouts(), "Reconciled,New,Hero:3");
}

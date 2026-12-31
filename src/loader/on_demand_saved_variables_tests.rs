//! Saved variables of addons that load during the game.

use std::fs;
use std::path::Path;

use rilua::LuaApiMut;
use rilua::vm::gc::collector::GcPhase;
use rilua::vm::state::LuaState;

use crate::lua_api::WowLuaEnv;
use crate::saved_variables::SavedVariablesManager;

use super::load_addon_with_saved_vars;

const COUNTER_CODE: &str = r#"
    local observer = CreateFrame("Frame")
    observer:RegisterEvent("ADDON_LOADED")
    observer:SetScript("OnEvent", function(_, _, name)
        if name ~= "Counter" then return end
        CountAtLoaded = AccountDB and (AccountDB.count .. ":" .. CharacterDB.count) or "none"
        AccountDB = AccountDB or { count = 0 }
        CharacterDB = CharacterDB or { count = 0 }
    end)
"#;
const COUNTER_SCOPES: &str =
    "## SavedVariables: AccountDB\n## SavedVariablesPerCharacter: CharacterDB";

struct Session {
    root: tempfile::TempDir,
    env: WowLuaEnv,
    manager: Option<SavedVariablesManager>,
}

impl Session {
    /// A session with one startup addon; `Counter` waits for a request.
    fn start() -> Self {
        let root = tempfile::tempdir().unwrap();
        write_addon(root.path(), "Starter", "## SavedVariables: StarterDB", "");
        write_addon(root.path(), "Counter", COUNTER_SCOPES, COUNTER_CODE);
        let mut env = WowLuaEnv::new().unwrap();
        env.state().borrow_mut().addon_base_paths = vec![root.path().to_path_buf()];
        let starter = root.path().join("Starter/Starter.toc");
        env.set_reload_loader(move |env, manager| {
            load_addon_with_saved_vars(&env.loader_env(), &starter, manager.as_mut().unwrap())
                .map(|_| ())
                .map_err(|error| crate::Error::Other(error.to_string()))
        });
        let mut manager = SavedVariablesManager::with_storage_dir(root.path().join("saved"));
        manager.set_character("Hero", "Realm");
        let starter = root.path().join("Starter/Starter.toc");
        load_addon_with_saved_vars(&env.loader_env(), &starter, &mut manager).unwrap();
        Self {
            root,
            env,
            manager: Some(manager),
        }
    }

    /// Load an addon, then run a full collection.
    fn load(&self, addon: &str) {
        self.env
            .exec(&format!(
                "assert(C_AddOns.LoadAddOn('{addon}')); collectgarbage('collect')"
            ))
            .unwrap();
    }

    fn reload(&mut self) {
        self.env.exec("ReloadUI()").unwrap();
        assert!(self.env.service_reload(&mut self.manager).unwrap());
    }

    fn saved(&self, file: &str) -> String {
        fs::read_to_string(self.root.path().join("saved").join(file)).unwrap()
    }

    fn count_at_loaded(&self) -> String {
        self.env.eval("return CountAtLoaded").unwrap()
    }
}

fn write_addon(root: &Path, name: &str, toc: &str, code: &str) {
    let addon = root.join(name);
    fs::create_dir(&addon).unwrap();
    let interface = crate::client_profile::ACTIVE_INTERFACE_VERSION;
    fs::write(
        addon.join(format!("{name}.toc")),
        format!("## Interface: {interface}\n## LoadOnDemand: 1\n{toc}\n{name}.lua\n"),
    )
    .unwrap();
    fs::write(addon.join(format!("{name}.lua")), code).unwrap();
}

fn run_saved(source: &str, assertion: &str) {
    let mut lua = rilua::Lua::new().unwrap();
    lua.exec(source).unwrap();
    lua.exec(assertion).unwrap();
}

#[test]
fn an_addon_on_demand_keeps_both_scopes_over_reload_and_quit() {
    let mut session = Session::start();
    session.load("Counter");
    assert_eq!(session.count_at_loaded(), "none");
    session
        .env
        .exec("AccountDB.count = 1; CharacterDB.count = 2")
        .unwrap();
    session.reload();
    session.env.exec("assert(AccountDB == nil)").unwrap();
    session.load("Counter");
    assert_eq!(session.count_at_loaded(), "1:2");

    session
        .env
        .exec("AccountDB.count = 3; CharacterDB.count = 4")
        .unwrap();
    session.env.finalize_session(&mut session.manager).unwrap();
    run_saved(
        &session.saved("Counter.lua"),
        "assert(AccountDB.count == 3)",
    );
    run_saved(
        &session.saved("Realm/Hero/Counter.lua"),
        "assert(CharacterDB.count == 4)",
    );
}

#[test]
fn an_addon_that_does_not_load_keeps_its_file() {
    let mut session = Session::start();
    session.load("Counter");
    session.reload();
    let content = "-- not written again\nAccountDB = { count = 7 }\n";
    fs::write(session.root.path().join("saved/Counter.lua"), content).unwrap();
    session.reload();
    assert_eq!(session.saved("Counter.lua"), content);
    session.env.finalize_session(&mut session.manager).unwrap();
    assert_eq!(session.saved("Counter.lua"), content);
    assert!(session.root.path().join("saved/Starter.lua").exists());
}

#[test]
fn an_addon_that_another_addon_file_loads_is_saved() {
    let mut session = Session::start();
    write_addon(
        session.root.path(),
        "Outer",
        "## SavedVariables: OuterDB",
        "OuterDB = { outer = true }; assert(C_AddOns.LoadAddOn('Counter'))",
    );
    session.load("Outer");
    session.env.exec("AccountDB.count = 5").unwrap();
    session.env.finalize_session(&mut session.manager).unwrap();
    run_saved(&session.saved("Outer.lua"), "assert(OuterDB.outer)");
    run_saved(
        &session.saved("Counter.lua"),
        "assert(AccountDB.count == 5)",
    );
}

#[test]
fn a_value_that_loads_during_a_collection_survives_it() {
    let session = Session::start();
    let saved = session.root.path().join("saved");
    fs::create_dir_all(&saved).unwrap();
    fs::write(saved.join("Counter.lua"), "AccountDB = { count = 7 }").unwrap();
    {
        let mut lua = session.env.rilua_mut();
        let state = lua.state_mut();
        while !globals_are_marked(state) {
            state.gc_step(1).unwrap();
        }
        SavedVariablesManager::with_storage_dir(saved)
            .init_for_addon(state, "Counter", &["AccountDB".into()], &[])
            .unwrap();
        while !state.gc_step(1024).unwrap() {}
    }
    session.env.exec("assert(AccountDB.count == 7)").unwrap();
}

/// The collector has finished the globals but not yet the rest of the marks.
fn globals_are_marked(state: &LuaState) -> bool {
    state.gc.gc_state.phase == GcPhase::Propagate
        && state
            .gc
            .tables
            .color(state.global)
            .is_some_and(|color| color.is_black())
}

/// Wrath loads the variables after the files, so its files cannot replace them.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_replaced_value_is_restored_after_a_collection() {
    let session = Session::start();
    write_addon(
        session.root.path(),
        "Marked",
        "## SavedVariables: MarkedDB",
        "MarkedDB = {}; collectgarbage('collect')",
    );
    let saved = session.root.path().join("saved");
    fs::create_dir_all(&saved).unwrap();
    fs::write(
        saved.join("Marked.lua"),
        "MarkedDB = { DataCode = '4', value = 'kept' }",
    )
    .unwrap();
    session.load("Marked");
    session
        .env
        .exec("assert(MarkedDB.value == 'kept')")
        .unwrap();
}

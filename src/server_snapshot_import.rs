//! Import the server state (action bars, macros, equipment sets, bags, keys, Edit Mode) captured by the ServerSnapshot addon.
//!
//! The addon writes account SavedVariables from a real client. During simulator
//! startup we load that file, pick the requested/latest character snapshot, and
//! seed the simulator state before Blizzard consumers initialize.

use sim_loading::server_snapshot_import::ENABLE_OVERRIDES_BODY;
use sim_loading::server_snapshot_import::KEYBINDINGS_BODY;
use sim_loading::server_snapshot_import::SERVER_SNAPSHOT_ADDON;
use sim_loading::server_snapshot_import::parse_addon_enable_overrides_text;
use sim_loading::server_snapshot_import::snapshot_chunk;
mod action_bars;
mod bags;
mod fields;

use crate::c_api::c_edit_mode_cache::copy_lua_value;
use crate::lua_api::WowLuaEnv;
use crate::saved_variables::SavedVariablesManager;
use rilua::{LuaApiMut, Val};
use sim_edit_mode::LayoutSnapshot;
use std::collections::HashMap;

/// One domain of the selected character, `Nil` when the capture does not have it.
fn snapshot_domain(env: &WowLuaEnv, name: &str) -> crate::Result<Val> {
    env.eval(&snapshot_chunk(&format!(
        "return type(snapshot) == 'table' and snapshot.{name} or nil"
    )))
}

/// Apply the selected `ServerSnapshotDB` character to action bars, macros, equipment sets and
/// carried bags. Returns the number of filled action slots.
pub fn apply_loaded_snapshot(env: &WowLuaEnv) -> crate::Result<i64> {
    let bags = bags::read(env)?;
    apply_keybindings(env)?;
    let imported = action_bars::apply(env)?;
    if let Some(bags) = bags {
        let changed = bags::apply(env, bags);
        bags::notify(env, &changed)?;
    }
    Ok(imported)
}

/// Write the captured keys as the client reads its binding file: `SetBinding` would
/// refuse an undeclared command on a customized key.
fn apply_keybindings(env: &WowLuaEnv) -> crate::Result<()> {
    let text: String = env.eval(&snapshot_chunk(KEYBINDINGS_BODY))?;
    if text.is_empty() {
        return Ok(());
    }
    for (key, command) in text.lines().filter_map(|line| line.split_once('\t')) {
        let bindings = &mut env.state().borrow_mut().keybindings;
        // Free the key first: a write of the command that it has clears its default flag.
        bindings.set(key, "");
        bindings.set(key, command);
    }
    env.fire_event("UPDATE_BINDINGS")
}

pub fn load_addon_enable_overrides(
    env: &WowLuaEnv,
    saved_vars: &mut SavedVariablesManager,
) -> crate::Result<HashMap<String, bool>> {
    env.loader_env()
        .with_state(|state| saved_vars.load_wtf_for_addon(state, SERVER_SNAPSHOT_ADDON))?;
    let text: String = env.eval(&snapshot_chunk(ENABLE_OVERRIDES_BODY))?;
    Ok(parse_addon_enable_overrides_text(&text))
}

/// Read the Edit Mode capture before the cache files are loaded, which then apply it
/// (`SavedVariablesManager::load_edit_mode_cache`).
pub fn read_edit_mode_layouts(
    env: &WowLuaEnv,
    saved_vars: &mut SavedVariablesManager,
) -> crate::Result<()> {
    env.loader_env()
        .with_state(|state| saved_vars.load_wtf_for_addon(state, SERVER_SNAPSHOT_ADDON))?;
    let capture = snapshot_domain(env, "editMode")?;
    if capture.is_nil() {
        return Ok(());
    }
    let capture = copy_lua_value(env.rilua_mut().state_mut(), capture)?;
    saved_vars.set_edit_mode_snapshot(LayoutSnapshot::from_capture(&capture));
    Ok(())
}

/// Load ServerSnapshot SavedVariables from the configured WTF source and apply them.
///
/// Returns the number of action slots imported. Missing saved variables are a
/// clean no-op. `load_wtf_for_addon` is idempotent (it tracks already-loaded
/// addons), so this is safe to call after `read_edit_mode_layouts` has already
/// pulled `ServerSnapshotDB` into the environment — `apply_loaded_snapshot`
/// no-ops when no usable snapshot is present.
pub fn load_from_saved_variables(
    env: &WowLuaEnv,
    saved_vars: &mut SavedVariablesManager,
) -> crate::Result<i64> {
    env.loader_env()
        .with_state(|state| saved_vars.load_wtf_for_addon(state, SERVER_SNAPSHOT_ADDON))?;
    apply_loaded_snapshot(env)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_addon_enable_overrides_reads_snapshot_addon_entries() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            ServerSnapshotDB = {
                lastCharacterKey = "Realm/Character",
                characters = {
                    ["Realm/Character"] = {
                        capturedAt = 1,
                        addons = {
                            entries = {
                                EllesmereUI = { enabled = false },
                                BetterBlizzFrames = { enabled = true },
                            },
                        },
                    },
                },
            }
            "#,
        )
        .expect("seed snapshot");
        let mut saved_vars = SavedVariablesManager::new();

        let overrides = load_addon_enable_overrides(&env, &mut saved_vars).expect("overrides");

        assert_eq!(overrides.get("EllesmereUI"), Some(&false));
        assert_eq!(overrides.get("BetterBlizzFrames"), Some(&true));
    }

    #[test]
    fn load_addon_enable_overrides_tolerates_missing_snapshot() {
        let env = WowLuaEnv::new().expect("env");
        let mut saved_vars = SavedVariablesManager::new();

        let overrides = load_addon_enable_overrides(&env, &mut saved_vars).expect("overrides");

        assert!(overrides.is_empty());
    }

    /// Declare actions as a client's binding file does: a key has no action that no file declares.
    fn declare_bindings(env: &WowLuaEnv, actions: &[&str]) {
        let directory = tempfile::tempdir().expect("temporary addon directory");
        let toc = directory.path().join("DeclaredBindings.toc");
        let bindings: String = actions
            .iter()
            .map(|action| format!("<Binding name=\"{action}\">return</Binding>"))
            .collect();
        std::fs::write(
            directory.path().join("Bindings.xml"),
            format!("<Bindings>{bindings}</Bindings>"),
        )
        .expect("write binding file");
        std::fs::write(&toc, "## AllowLoad: 1\nBindings.xml\n").expect("write TOC");
        crate::loader::load_addon(&env.loader_env(), &toc).expect("load bindings");
    }

    #[test]
    fn apply_loaded_snapshot_imports_keybindings_before_action_bars() {
        let env = WowLuaEnv::new().expect("env");
        declare_bindings(&env, &["TARGETSELF", "TOGGLEWORLDMAP"]);
        env.exec(
            r#"
            ServerSnapshotDB = {
                lastCharacterKey = "Realm/Character",
                characters = {
                    ["Realm/Character"] = {
                        capturedAt = 1,
                        keybindings = {
                            keys = {
                                F1 = "",
                                ["CTRL-M"] = "TOGGLEWORLDMAP",
                            },
                        },
                        actionBars = { slots = {} },
                    },
                },
            }
            "#,
        )
        .expect("seed snapshot");

        let imported = apply_loaded_snapshot(&env).expect("apply snapshot");
        let (f1_action, map_action): (String, String) = env
            .eval(r#"return GetBindingAction("F1"), GetBindingAction("CTRL-M")"#)
            .expect("read bindings");

        assert_eq!(imported, 0);
        assert_eq!(f1_action, "");
        assert_eq!(map_action, "TOGGLEWORLDMAP");
    }

    #[test]
    fn apply_loaded_snapshot_replaces_a_customized_key_with_an_undeclared_command() {
        let env = WowLuaEnv::new().expect("env");
        declare_bindings(&env, &["TOGGLEWORLDMAP"]);
        env.exec(
            r#"
            SetBinding("CTRL-M", "TOGGLEWORLDMAP")
            local keys = { ["CTRL-M"] = "ABSENTADDON_TOGGLE" }
            ServerSnapshotDB = {
                lastCharacterKey = "Realm/Character",
                characters = { ["Realm/Character"] = { keybindings = { keys = keys } } },
            }
            "#,
        )
        .expect("seed snapshot");

        apply_loaded_snapshot(&env).expect("apply snapshot");

        env.exec(r#"assert(GetBindingKey("ABSENTADDON_TOGGLE") == "CTRL-M")"#)
            .expect("the snapshot key is imported");
    }

    #[test]
    fn apply_loaded_snapshot_ignores_binding_rows_for_key_actions() {
        let env = WowLuaEnv::new().expect("env");
        declare_bindings(
            &env,
            &["TOGGLECHARACTER0", "TOGGLESPELLBOOK", "TOGGLEWORLDMAP"],
        );
        env.exec(BINDING_ROWS_SNAPSHOT).expect("seed snapshot");
        let original_c: String = env.eval(r#"return GetBindingAction("C")"#).unwrap();
        assert_eq!(original_c, "TOGGLECHARACTER0");

        apply_loaded_snapshot(&env).expect("apply snapshot");
        let (c_action, map_action, s_action): (String, String, String) = env
            .eval(r#"return GetBindingAction("C"), GetBindingAction("CTRL-M"), GetBindingAction("S")"#)
            .expect("read bindings");

        assert_eq!(c_action, "TOGGLEWORLDMAP", "sampled keys are imported");
        assert_eq!(
            map_action, "",
            "binding rows are metadata and must not create unsampled key overrides"
        );
        assert_eq!(
            s_action, "TOGGLESPELLBOOK",
            "binding rows are metadata and must not let contextual housing actions shadow defaults"
        );
    }

    const BINDING_ROWS_SNAPSHOT: &str = r#"
        ServerSnapshotDB = {
            lastCharacterKey = "Realm/Character",
            characters = {
                ["Realm/Character"] = {
                    capturedAt = 1,
                    keybindings = {
                        keys = { C = "TOGGLEWORLDMAP" },
                        entries = {
                            { action = "HOUSING_TOGGLEDECORSNAPMODE", keys = { "C" } },
                            { action = "TOGGLEWORLDMAP", keys = { "CTRL-M" } },
                            { action = "HOUSING_LAYOUTCAMERA_DOWN", keys = { "S" } },
                        },
                    },
                    actionBars = { slots = {} },
                },
            },
        }
    "#;
}

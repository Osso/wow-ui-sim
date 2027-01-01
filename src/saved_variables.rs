pub use sim_base::saved_variables::SavedVariablesManager;
pub use sim_base::saved_variables::WtfConfig;
#[cfg(test)]
use sim_base::saved_variables::get_global;
pub use sim_base::saved_variables::saved_variables_storage_dir;
#[path = "saved_variables_parse.rs"]
mod saved_variables_parse;
#[path = "saved_variables_serialize.rs"]
mod saved_variables_serialize;

#[cfg(test)]
mod tests {
    use std::fs;

    use crate::lua_api::WowLuaEnv;
    use crate::lua_api::methods::table_get_static;
    use rilua::LuaApiMut;
    use rilua::Val;

    use super::{SavedVariablesManager, WtfConfig, get_global};

    #[test]
    fn oversized_local_saved_variables_fail_instead_of_counting_as_loaded() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::write(
            dir.path().join("HugeAddon.lua"),
            "\nHugeDB = { value = 'should not load' }\n",
        )
        .expect("write saved variables");

        let env = WowLuaEnv::new().expect("env");
        let mut mgr = SavedVariablesManager::with_storage_dir(dir.path().to_path_buf());
        mgr.set_max_load_bytes(Some(8));

        {
            let mut lua = env.rilua_mut();
            let error = mgr
                .init_for_addon(lua.state_mut(), "HugeAddon", &["HugeDB".to_string()], &[])
                .expect_err("oversized input is a load failure");
            assert!(error.to_string().contains("byte limit"));
        }

        let value_type: String = env.eval("return type(HugeDB)").expect("probe should run");
        assert_eq!(value_type, "nil");
    }

    #[test]
    fn wtf_saved_variables_win_over_simulator_storage() {
        let local_dir = tempfile::tempdir().expect("local tempdir");
        let wtf_dir = tempfile::tempdir().expect("wtf tempdir");
        let wtf_account_dir = wtf_dir.path().join("Account/TestAccount/SavedVariables");
        fs::create_dir_all(&wtf_account_dir).expect("create wtf saved variables dir");
        fs::write(
            wtf_account_dir.join("BlizzMove.lua"),
            "\nBlizzMoveDB = { source = 'wtf' }\n",
        )
        .expect("write wtf saved variables");
        fs::write(
            local_dir.path().join("BlizzMove.lua"),
            "\nBlizzMoveDB = { source = 'local' }\n",
        )
        .expect("write local saved variables");

        let env = WowLuaEnv::new().expect("env");
        let mut mgr = SavedVariablesManager::with_storage_dir(local_dir.path().to_path_buf());
        mgr.set_wtf_config(WtfConfig::new(
            wtf_dir.path(),
            "TestAccount",
            "TestRealm",
            "TestCharacter",
        ));
        let saved_vars = ["BlizzMoveDB".to_string()];

        {
            let mut lua = env.rilua_mut();
            let loaded = mgr
                .load_wtf_for_addon(lua.state_mut(), "BlizzMove")
                .expect("wtf load should succeed");
            assert_eq!(loaded, 1);
            mgr.init_for_addon(lua.state_mut(), "BlizzMove", &saved_vars, &[])
                .expect("saved variable init should not fail");
        }

        let source: String = env
            .eval("return BlizzMoveDB.source")
            .expect("probe should run");
        assert_eq!(source, "wtf");
    }

    #[test]
    fn saved_variables_restore_after_addon_top_level_defaults() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::write(
            dir.path().join("GTFO.lua"),
            "\nGTFOData = { [\"DataCode\"] = \"4\", [\"source\"] = \"saved\" }\n",
        )
        .expect("write saved variables");

        let env = WowLuaEnv::new().expect("env");
        let mut mgr = SavedVariablesManager::with_storage_dir(dir.path().to_path_buf());
        let saved_vars = ["GTFOData".to_string()];

        {
            let mut lua = env.rilua_mut();
            mgr.init_for_addon(lua.state_mut(), "GTFO", &saved_vars, &[])
                .expect("saved variable init should not fail");
        }

        env.exec("GTFOData = {}")
            .expect("addon top-level defaults should run");

        {
            let mut lua = env.rilua_mut();
            let restored =
                SavedVariablesManager::restore_clobbered_globals(lua.state_mut(), "GTFO");
            assert_eq!(restored, 1);
        }

        let data_code: String = env
            .eval("return GTFOData.DataCode")
            .expect("probe should run");
        let source: String = env
            .eval("return GTFOData.source")
            .expect("probe should run");
        assert_eq!(data_code, "4");
        assert_eq!(source, "saved");
    }

    #[test]
    fn saved_variables_table_size_cache_persists_between_manager_instances() {
        let dir = tempfile::tempdir().expect("tempdir");
        let saved_vars_file = dir.path().join("Large.lua");
        fs::write(
            &saved_vars_file,
            r#"
                TEST_SV = {
                    child = {
                        k1 = true, k2 = true, k3 = true,
                        k4 = true, k5 = true, k6 = true,
                        k7 = true, k8 = true, k9 = true,
                    },
                }
            "#,
        )
        .expect("write saved variables");

        let env = WowLuaEnv::new().expect("env");
        {
            let mut lua = env.rilua_mut();
            let mut manager = SavedVariablesManager::with_storage_dir(dir.path().to_path_buf());
            manager
                .init_for_addon(lua.state_mut(), "Large", &["TEST_SV".to_string()], &[])
                .expect("initial parse should persist table sizes");
        }

        fs::write(
            &saved_vars_file,
            r#"
                TEST_SV = {
                    child = {
                        k1 = true,
                    },
                }
            "#,
        )
        .expect("rewrite saved variables");

        {
            let mut lua = env.rilua_mut();
            let mut manager = SavedVariablesManager::with_storage_dir(dir.path().to_path_buf());
            manager
                .init_for_addon(lua.state_mut(), "Large", &["TEST_SV".to_string()], &[])
                .expect("second parse should use persisted table sizes");

            let state = lua.state_mut();
            let root = get_global(state, "TEST_SV");
            let child = table_get_static(state, root, "child");
            let Val::Table(child_ref) = child else {
                panic!("TEST_SV.child should be a table");
            };
            let child_table = state.gc.tables.get(child_ref).unwrap();
            assert_eq!(child_table.hash_size(), 16);
        }
    }
}

#[cfg(test)]
use rilua::Val;
#[cfg(test)]
use sim_base::saved_variables::saved_variables_parse::MAX_CACHED_TABLE_PATH_BYTES;
#[cfg(test)]
pub(super) use sim_base::saved_variables::saved_variables_parse::SavedVariablesTableSize;
#[cfg(test)]
pub(super) use sim_base::saved_variables::saved_variables_parse::SavedVariablesTableSizeCache;
#[cfg(test)]
pub(super) use sim_base::saved_variables::saved_variables_parse::parse_saved_variables_file_with_cache;

#[cfg(test)]
mod tests {
    use super::super::get_global;
    use super::*;
    use crate::lua_api::WowLuaEnv;
    use rilua::LuaApiMut;

    #[test]
    fn parses_saved_variable_assignments_without_lua_compilation() {
        let env = WowLuaEnv::new().unwrap();
        let mut lua = env.rilua_mut();
        let state = lua.state_mut();

        parse_saved_variables_file_with_cache(
            state,
            r#"
                TEST_SV = {
                    ["name"] = "hello\nworld",
                    count = 3,
                    true,
                    [42] = false,
                }
                "#,
            None,
        )
        .unwrap();

        assert!(matches!(get_global(state, "TEST_SV"), Val::Table(_)));
        drop(lua);

        let (name, count): (String, i32) = env.eval("return TEST_SV.name, TEST_SV.count").unwrap();
        assert_eq!(name, "hello\nworld");
        assert_eq!(count, 3);
    }

    #[test]
    fn preserves_utf8_strings() {
        let env = WowLuaEnv::new().unwrap();
        {
            let mut lua = env.rilua_mut();
            parse_saved_variables_file_with_cache(
                lua.state_mut(),
                r#"
                    TEST_SV = {
                        ["localized"] = "Café",
                    }
                    "#,
                None,
            )
            .unwrap();
        }

        let localized: String = env.eval("return TEST_SV.localized").unwrap();
        assert_eq!(localized, "Café");
    }

    #[test]
    fn records_table_sizes_by_stable_path() {
        let env = WowLuaEnv::new().unwrap();
        let mut lua = env.rilua_mut();
        let mut cache = SavedVariablesTableSizeCache::default();

        parse_saved_variables_file_with_cache(
            lua.state_mut(),
            r#"
                TEST_SV = {
                    account = {
                        enabled = true,
                        count = 3,
                    },
                    list = {
                        "one",
                        "two",
                    },
                }
                "#,
            Some(&mut cache),
        )
        .unwrap();

        assert_eq!(
            cache.get("TEST_SV.account"),
            Some(SavedVariablesTableSize {
                array_count: 0,
                hash_count: 2,
            })
        );
        assert_eq!(
            cache.get("TEST_SV.list"),
            Some(SavedVariablesTableSize {
                array_count: 2,
                hash_count: 0,
            })
        );
    }

    #[test]
    fn uses_recorded_table_size_when_allocating_table() {
        let env = WowLuaEnv::new().unwrap();
        let mut lua = env.rilua_mut();
        let mut cache = SavedVariablesTableSizeCache::default();
        cache.insert(
            "TEST_SV",
            SavedVariablesTableSize {
                array_count: 8,
                hash_count: 16,
            },
        );

        parse_saved_variables_file_with_cache(
            lua.state_mut(),
            r#"
                TEST_SV = {
                    first = true,
                }
                "#,
            Some(&mut cache),
        )
        .unwrap();

        let Val::Table(table_ref) = get_global(lua.state_mut(), "TEST_SV") else {
            panic!("TEST_SV should be a table");
        };
        let table = lua.state_mut().gc.tables.get(table_ref).unwrap();
        assert_eq!(table.array_len(), 8);
        assert_eq!(table.hash_size(), 16);
    }

    #[test]
    fn drops_table_size_paths_after_oversized_key() {
        let env = WowLuaEnv::new().unwrap();
        let mut lua = env.rilua_mut();
        let mut cache = SavedVariablesTableSizeCache::default();
        let long_key = "x".repeat(MAX_CACHED_TABLE_PATH_BYTES);
        let source = format!(
            r#"
                TEST_SV = {{
                    ["{long_key}"] = {{
                        child = {{}},
                    }},
                }}
                "#
        );

        parse_saved_variables_file_with_cache(lua.state_mut(), &source, Some(&mut cache)).unwrap();

        let longest_path = cache.iter().map(|(path, _)| path.len()).max().unwrap_or(0);
        assert!(longest_path <= MAX_CACHED_TABLE_PATH_BYTES);
        assert!(cache.get("TEST_SV").is_some());
    }
}

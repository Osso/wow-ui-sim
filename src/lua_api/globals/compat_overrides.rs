pub use sim_loading::lua_api::globals::compat_overrides::register_all;
#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn math_and_table_aliases_match_profile_provider() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        #[cfg(not(feature = "client-wrath"))]
        load_cached_compat_provider(&env);
        assert_math_and_table_aliases(&env);
    }

    #[cfg(not(feature = "client-wrath"))]
    fn load_cached_compat_provider(env: &WowLuaEnv) {
        let ui = crate::blizzard_ui_sync::default_cache_addons_path().expect("Blizzard UI cache");
        let source = std::fs::read_to_string(ui.join("Blizzard_SharedXMLBase/Compat.lua"))
            .expect("cached Blizzard Compat.lua source should exist");
        env.exec(&source)
            .expect("cached Blizzard Compat.lua source should execute");
    }

    fn assert_math_and_table_aliases(env: &WowLuaEnv) {
        let result: String = env
            .eval(
                r#"
                local values = { 3, 1, 2 }
                sort(values)

                if abs(-4) ~= 4 then return "bad_abs" end
                if ceil(1.2) ~= 2 then return "bad_ceil" end
                if floor(1.8) ~= 1 then return "bad_floor" end
                if max(1, 3, 2) ~= 3 then return "bad_max" end
                if min(1, 3, 2) ~= 1 then return "bad_min" end
                if strlen("abcd") ~= 4 then return "bad_strlen" end
                if values[1] ~= 1 or values[2] ~= 2 or values[3] ~= 3 then
                    return "bad_sort"
                end

                return "ok"
                "#,
            )
            .expect("profile math and table alias probe should run");
        assert_eq!(result, "ok");
    }

    #[test]
    fn installs_legacy_bit_library() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        let result: String = env
            .eval(
                r#"
                if bit.band(12, 10) ~= 8 then return "band" end
                if bit.bor(12, 10) ~= 14 then return "bor" end
                if bit.bxor(12, 10) ~= 6 then return "bxor" end
                if bit.bnot(0) ~= 4294967295 then return "bnot" end
                if bit.lshift(1, 3) ~= 8 then return "lshift" end
                if bit.rshift(16, 2) ~= 4 then return "rshift" end
                if bit.arshift(16, 2) ~= 4 then return "arshift" end
                if bit.mod(17, 5) ~= 2 then return "mod" end
                if bit.mod(5, 0.5) ~= 2 then return "mod_half" end
                if bit.mod(5, 0) ~= math.huge then return "mod_zero" end
                if bit.mod(5, -0.5) ~= -2 then return "mod_negative_half" end
                return "ok"
                "#,
            )
            .expect("bit compatibility probe should run");

        assert_eq!(result, "ok");
    }
}

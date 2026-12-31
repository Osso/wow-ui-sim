//! Base names of the two Lua environments: `_G` and the secure one (`__secureenv`).
//!
//! The lists are clean-room answers 344, 374 and 375: VERIFIED for Retail, PTR, Forever and
//! Mists, INFERRED for Era and Anniversary. The native lists of Wrath are UNKNOWN; its
//! rule is that `_G` has no loader, no `string.dump` and no `math.randomseed`.
//!
//! `env_init::remove_non_native_base_names` and `secure_env_global_snapshot` obey them.

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

/// Names that native code sets in no environment: loaders and host libraries.
const ABSENT_IN_BOTH: &[&str] = &[
    "dofile", "loadfile", "load", "require", "package", "module", "io", "os",
];

/// Names that `_G` has and native code does not set in the secure environment. `print`
/// is native in neither; the simulator sets it in `_G` (`tests/secure_print.rs`).
const ONLY_IN_G: &[&str] = &[
    "_VERSION",
    "addframetext",
    "collectgarbage",
    "coroutine",
    "debuglocals",
    "debugstack",
    "difftime",
    "fastrandom",
    "gcinfo",
    "hooksecurefunc",
    "issecurevalue",
    "issecurevariable",
    "loadstring",
    "loadstring_untainted",
    "newproxy",
    "print",
    "rawequal",
    "seterrorhandler",
    "setsecurehookforbidden",
    "strsplittable",
    "xpcall",
];

/// The 39 names that the native constructor copies from `_G`.
const SECURE_BASE: &[&str] = &[
    "assert",
    "bit",
    "date",
    "error",
    "forceinsecure",
    "GetCurrentEnvironment",
    "geterrorhandler",
    "getfenv",
    "GetGlobalEnvironment",
    "getmetatable",
    "ipairs",
    "issecure",
    "math",
    "next",
    "pairs",
    "pcall",
    "pcallwithenv",
    "rawget",
    "rawset",
    "securecall",
    "securecallfunction",
    "secureexecuterange",
    "select",
    "setfenv",
    "setmetatable",
    "string",
    "strcmputf8i",
    "strconcat",
    "strjoin",
    "strlenutf8",
    "strsplit",
    "table",
    "time",
    "tonumber",
    "tostring",
    "type",
    "unpack",
    "IsInGlobalEnvironment",
    "SwapToGlobalEnvironment",
];

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

fn has_native_lists() -> bool {
    ACTIVE != ClientProfile::Wrath
}

/// The types of the raw value of `name` in `_G` and in the secure environment.
fn probe(env: &WowLuaEnv, name: &str) -> (String, String) {
    let script =
        format!(r#"return type(rawget(_G, "{name}")), type(rawget(__secureenv, "{name}"))"#);
    env.eval(&script).expect("read both environments")
}

/// The names of `names` that the environment `table` has.
fn present(env: &WowLuaEnv, table: &str, names: &[&str]) -> String {
    let list = names.join(" ");
    let script = format!(
        r#"
        local found = {{}}
        for name in ("{list}"):gmatch("%S+") do
            if rawget({table}, name) ~= nil then found[#found + 1] = name end
        end
        return table.concat(found, " ")
        "#
    );
    env.eval(&script).expect("read the environment")
}

#[test]
fn no_environment_has_a_loader_or_a_host_library() {
    let env = env();
    if has_native_lists() {
        assert_eq!(present(&env, "_G", ABSENT_IN_BOTH), "");
        assert_eq!(present(&env, "__secureenv", ABSENT_IN_BOTH), "");
    } else {
        let sandboxed = ["dofile", "loadfile", "require"];
        assert_eq!(present(&env, "_G", &sandboxed), "");
    }
}

#[test]
fn the_secure_environment_has_only_the_native_base_names() {
    if !has_native_lists() {
        return;
    }
    let env = env();
    assert_eq!(present(&env, "__secureenv", ONLY_IN_G), "");
    assert_eq!(present(&env, "__secureenv", &["debug"]), "");
    let base = SECURE_BASE.join(" ");
    assert_eq!(present(&env, "__secureenv", SECURE_BASE), base);
    assert_eq!(present(&env, "_G", SECURE_BASE), base);
}

/// An addon with `UseSecureEnvironment` makes PTR and Forever copy the names that are
/// new in `_G`; that copy must obey the same list.
#[test]
fn a_secure_addon_does_not_bring_a_name_back() {
    if !has_native_lists() {
        return;
    }
    let env = env();
    let directory = tempfile::tempdir().expect("create the addon directory");
    let addon = directory.path().join("Blizzard_SecureNames");
    std::fs::create_dir(&addon).expect("create the addon");
    let toc = addon.join("Blizzard_SecureNames.toc");
    std::fs::write(
        &toc,
        "## Interface: 120100\n## UseSecureEnvironment: 1\nRead.lua\n",
    )
    .expect("write the TOC");
    std::fs::write(
        addon.join("Read.lua"),
        "SecureNamesRead = debug == nil and xpcall == nil",
    )
    .expect("write the Lua file");
    let result = wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).expect("load the addon");
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert_eq!(
        present(&env, "__secureenv", &["SecureNamesRead"]),
        "SecureNamesRead"
    );
    assert_eq!(present(&env, "__secureenv", ONLY_IN_G), "");
    let read: bool = env
        .eval("return rawget(__secureenv, 'SecureNamesRead')")
        .expect("read the addon result");
    assert!(read, "secure code sees `debug` or `xpcall`");
}

#[test]
fn the_secure_libraries_are_separate_tables_with_the_same_functions() {
    if !has_native_lists() {
        return;
    }
    let shared: String = env()
        .eval(
            r#"
            local wrong = {}
            for name, member in pairs({ bit = "band", math = "floor", string = "len", table = "insert" }) do
                local public, secure = rawget(_G, name), rawget(__secureenv, name)
                public.sharedLibraryProbe = true
                if public == secure or secure.sharedLibraryProbe or public[member] ~= secure[member] then
                    wrong[#wrong + 1] = name
                end
                public.sharedLibraryProbe = nil
            end
            return table.concat(wrong, " ")
            "#,
        )
        .expect("compare the libraries");
    assert_eq!(shared, "");
}

#[test]
fn import_is_only_available_on_module_profiles_in_both_environments() {
    let env = env();
    let (g, secure) = probe(&env, "import");
    let expected = if matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        "function"
    } else {
        "nil"
    };
    assert_eq!(g, expected);
    assert_eq!(secure, expected);
    #[cfg(feature = "client-wowforever")]
    {
        let (public_ok, secure_ok): (bool, bool) = env
            .eval("local public = pcall(import, 'os'); local secure = pcall(__secureenv.import, 'os'); return public, secure")
            .unwrap();
        assert!(!public_ok, "Forever import must not load host packages");
        assert!(!secure_ok, "secure import must not load host packages");
    }
}

#[test]
fn string_dump_and_math_randomseed_are_absent() {
    let env = env();
    let absent = |table: &str| -> bool {
        let script = format!(
            "return rawget({table}, 'string').dump == nil and rawget({table}, 'math').randomseed == nil"
        );
        env.eval(&script).expect("read the libraries")
    };
    assert!(absent("_G"));
    assert!(!has_native_lists() || absent("__secureenv"));
}

#[test]
fn dynamic_string_methods_use_sandboxed_string_table() {
    let env = env();
    env.eval::<()>(
        r#"
        local stringMeta = debug.getmetatable("")
        stringMeta.__index = {}
        "#,
    )
    .unwrap();
    env.sync_string_metatable_to_global_string();
    let (same_index, result): (bool, String) = env
        .eval(
            r#"
            string.TEST_DYNAMIC_METHOD = function(str)
                return str .. ":ok"
            end
            return debug.getmetatable("").__index == string,
                   ("probe"):TEST_DYNAMIC_METHOD()
            "#,
        )
        .unwrap();

    assert!(
        same_index,
        "string method lookup must read the sandboxed _G.string table"
    );
    assert_eq!(result, "probe:ok");
}

/// Only the secure environment can have this name: VERIFIED for Retail, PTR and Forever. The
/// captures of the other clients do not have it.
#[test]
fn addons_have_no_get_forbidden_object_table() {
    assert_eq!(probe(&env(), "GetForbiddenObjectTable").0, "nil");
}

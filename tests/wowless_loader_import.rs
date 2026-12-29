#![cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
use crate::common::wowless_loader_fixture::{load_addon, write_addon};

fn import_fixture(script: &str) -> wow_ui_sim::lua_api::WowLuaEnv {
    let root = tempfile::tempdir().unwrap();
    for (addon, files) in [
        ("ImportLib", &[("Init.lua", "return 'optinit'")][..]),
        ("ImportOther", &[("module.lua", "return 'nondep'")][..]),
    ] {
        write_addon(root.path(), addon, "", files);
    }
    let env = load_addon(root.path(), "ImportLib");
    let other = root
        .path()
        .join("Interface/AddOns/ImportOther/ImportOther.toc");
    let result = wow_ui_sim::loader::load_addon(&env.loader_env(), &other).unwrap();
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    let toc = write_addon(
        root.path(),
        "ImportHost",
        "## OptionalDeps: ImportLib\n",
        &[("init.lua", ""), ("Main.lua", script)],
    );
    let result = wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    env
}

#[test]
fn wowless_loader_imports_bare_self_and_optional_addon_init() {
    import_fixture(
        r#"
        local values = {n = 0}
        local function capture(...)
            values = {n = select('#', ...), ...}
        end
        capture(pcall(function() return import('ImportHost') end))
        assert(values.n == 2 and values[1] == true and values[2] == nil)
        capture(pcall(function() return import('ImportLib') end))
        assert(values.n == 2 and values[1] == true and values[2] == 'optinit')
        capture(pcall(function() return import('ImportLib.init') end))
        assert(values.n == 2 and values[1] == true and values[2] == 'optinit')
    "#,
    );
}

#[test]
fn wowless_loader_import_pcall_has_no_immediate_module_caller() {
    import_fixture(
        r#"
        local function check(expected_ok, expected_value, name)
            local function capture(...)
                assert(select('#', ...) == 2)
                local ok, value = ...
                assert(ok == expected_ok and value == expected_value, tostring(value))
            end
            capture(pcall(import, name))
        end
        check(true, 'nondep', 'ImportOther.module')
        check(false, "Invalid import: Can't perform a relative import from a non-module", '.NoDirect')
    "#,
    );
}

#[test]
fn wowless_loader_import_checks_its_argument_and_ignores_text_after_a_nul() {
    import_fixture(
        r#"
        local function fails(message, ...)
            local ok, err = pcall(import, ...)
            assert(not ok and err == message, tostring(err))
        end
        fails('Usage: import(moduleName)')
        fails('Usage: import(moduleName)', {})
        fails('Usage: import(moduleName)', 5)
        fails('Invalid import: Module name is empty', '')
        fails('Invalid import: Module name is empty', '\0ImportLib')
        assert(import('ImportLib\0.Ignored', 'extra argument') == 'optinit')
        assert(import('.') == nil)
        "#,
    );
}

#[test]
fn wowless_loader_import_errors_name_the_file_and_call_line() {
    import_fixture(
        r#"local function check(expected, ok, err)
    assert(not ok and err == expected, tostring(err))
end
local path = 'Interface/AddOns/ImportHost/Main.lua:'
local missing = path .. '7: Invalid import: No module with that name exists'
local nondep = path .. '8: Invalid import: Modules from other addons may only be imported if the calling addon has a direct dependency on the addon being imported'
check(missing, pcall(function() return import('.Absent') end))
check(nondep, pcall(function() return import('ImportOther.module') end))
"#,
    );
}

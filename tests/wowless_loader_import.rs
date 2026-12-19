use crate::common::wowless_loader_fixture::write_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn wowless_loader_import_errors_and_optional_init_modules() {
    let root = tempfile::tempdir().unwrap();
    let lib = write_addon(
        root.path(),
        "ImportLib",
        "",
        &[
            ("Init.lua", "return 'optinit'"),
            ("module.lua", "return 'optional'"),
        ],
    );
    let other = write_addon(
        root.path(),
        "ImportOther",
        "",
        &[("module.lua", "return 'nondep'")],
    );
    let dep = write_addon(
        root.path(),
        "ImportDep",
        "",
        &[("module.lua", "return 'dep'")],
    );
    let env = WowLuaEnv::new().unwrap();
    for toc in [&lib, &other, &dep] {
        let result = wow_ui_sim::loader::load_addon(&env.loader_env(), toc).unwrap();
        assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    }
    let main = r#"_G.import_results = {}
local function capture(...) return { n = select('#', ...), ... } end
_G.import_results.self = capture(pcall(function()
  return import('ImportHost')
end))
_G.import_results.optional = capture(pcall(function()
  return import('ImportLib')
end))
_G.import_results.optional_init = capture(pcall(function()
  return import('ImportLib.init')
end))
_G.import_results.pcall_import = capture(pcall(import, 'ImportOther.module'))
_G.import_results.relative_pcall = capture(pcall(import, '.NoDirect'))
_G.import_results.missing = capture(pcall(function()
  return import('.Absent')
end))
_G.import_results.nondep = capture(pcall(function()
  return import('ImportOther.module')
end))
"#;
    let missing_line = main
        .lines()
        .position(|line| line.contains("import('.Absent')"))
        .unwrap()
        + 1;
    let nondep_line = main
        .lines()
        .position(|line| line.contains("import('ImportOther.module')"))
        .unwrap()
        + 1;
    let toc = write_addon(
        root.path(),
        "ImportHost",
        "## OptionalDeps: ImportLib\n## Dependencies: ImportDep\n",
        &[("init.lua", ""), ("Main.lua", main)],
    );
    let result = wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);

    let nodependency = "Invalid import: Modules from other addons may only be imported if the calling addon has a direct dependency on the addon being imported";
    let missing_error = format!(
        "Interface/AddOns/ImportHost/Main.lua:{missing_line}: Invalid import: No module with that name exists"
    );
    let nondep_error =
        format!("Interface/AddOns/ImportHost/Main.lua:{nondep_line}: {nodependency}");
    let failures: String = env
        .eval(&format!(
            r#"
            local r = import_results
            local failures = {{}}
            local function expect(value, label)
                if not value then table.insert(failures, label) end
            end
            expect(r.self.n == 2 and r.self[1] == true and r.self[2] == nil, 'bare_self')
            expect(r.optional.n == 2 and r.optional[1] == true and r.optional[2] == 'optinit', 'bare_optional')
            expect(r.optional_init.n == 2 and r.optional_init[1] == true and r.optional_init[2] == 'optinit', 'optional_init')
            expect(r.pcall_import.n == 2 and r.pcall_import[1] == true and r.pcall_import[2] == 'nondep', 'pcall_import')
            expect(r.relative_pcall.n == 2 and r.relative_pcall[1] == false and r.relative_pcall[2] == "Invalid import: Can't perform a relative import from a non-module", 'relative_pcall: ' .. tostring(r.relative_pcall[2]))
            expect(r.missing.n == 2 and r.missing[1] == false and r.missing[2] == {missing_error:?}, 'missing: ' .. tostring(r.missing[2]))
            expect(r.nondep.n == 2 and r.nondep[1] == false and r.nondep[2] == {nondep_error:?}, 'nondep: ' .. tostring(r.nondep[2]))
            return table.concat(failures, '\n')
            "#,
        ))
        .unwrap();
    assert!(failures.is_empty(), "import failures:\n{failures}");
}

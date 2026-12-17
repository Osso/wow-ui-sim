//! Regression coverage for full `_G` enumeration and `next` cursor validity.

#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/prefork_full_ui_preload.rs"]
mod prefork_full_ui_preload;

use std::path::Path;
use wow_ui_sim::lua_api::WowLuaEnv;

const GLOBALS_WORKLOAD_ADDON: &str = r#"
local data = _G.__globals_test_data
local expectedEnum = _G.__globals_test_enum

local function assertValue(actual, expected)
  if type(actual) ~= type(expected) then
    error('type mismatch: ' .. type(actual) .. ' ~= ' .. type(expected))
  end
  if type(actual) == 'table' then
    for k, v in pairs(expected) do
      assertValue(actual[k], v)
    end
    for k in pairs(actual) do
      if expected[k] == nil then
        error('extra key: ' .. tostring(k))
      end
    end
    return
  end
  if actual ~= expected then
    error('value mismatch')
  end
end

local function runGlobalsBuilder()
  local firstSeen, secondSeen, passiveSeen, markers = 0, 0, 0, 0
  local function observe(k, v)
    if k == '__globals_test_passive_string' and v == 'passive-string' then
      markers = markers + 1
    elseif k == '__globals_test_passive_table' and type(v) == 'table' and v.marker == 'passive-table' then
      markers = markers + 1
    elseif k == '__globals_test_passive_number' and v == 424242 then
      markers = markers + 1
    end
  end
  local tests = {
    Enum = function()
      assertValue(_G.Enum, expectedEnum)
    end,
  }
  for k, v in pairs(data) do
    if k ~= 'Enum' then
      tests[k] = function()
        assertValue(_G[k], v)
      end
    end
  end
  local genums = {}
  for k, v in pairs(_G) do
    firstSeen = firstSeen + 1
    observe(k, v)
    local ty = type(v)
    if ty == 'string' or ty == 'table' or ty == 'number' then
      passiveSeen = passiveSeen + 1
    end
    if k:sub(1, 7) == 'NUM_LE_' then
      genums[k:sub(5, -2)] = true
      tests[k] = tests[k] or function()
        error('missing, has value ' .. tostring(v))
      end
    end
  end
  local exceptions = {
    LE_EXPANSION = true,
    LE_GAME_ERR = true,
  }
  for k in pairs(exceptions) do
    genums[k] = true
  end
  for k, v in pairs(_G) do
    secondSeen = secondSeen + 1
    observe(k, v)
    for gk in pairs(genums) do
      if k:sub(1, #gk) == gk then
        tests[k] = tests[k] or function()
          error('missing, has value ' .. tostring(v))
        end
      end
    end
  end
  return tests, firstSeen, secondSeen, passiveSeen, markers
end

_G.__globals_workload_run = function()
  local tests, firstSeen, secondSeen, passiveSeen, markers = runGlobalsBuilder()
  local count = 0
  for _, check in pairs(tests) do
    check()
    count = count + 1
  end
  _G.GlobalsWorkloadStats = {
    checks = count,
    firstSeen = firstSeen,
    secondSeen = secondSeen,
    passiveSeen = passiveSeen,
    markers = markers,
  }
end
"#;

fn create_workload_addon(root: &Path) -> std::path::PathBuf {
    let addon_dir = root.join("GlobalsWorkloadProbe");
    std::fs::create_dir_all(&addon_dir).unwrap();
    let toc_path = addon_dir.join("GlobalsWorkloadProbe.toc");
    std::fs::write(
        &toc_path,
        "## Interface: 120000\nGlobalsWorkloadProbe.lua\n",
    )
    .unwrap();
    std::fs::write(
        addon_dir.join("GlobalsWorkloadProbe.lua"),
        GLOBALS_WORKLOAD_ADDON,
    )
    .unwrap();
    toc_path
}

fn prepare_globals_fixture(env: &WowLuaEnv) {
    env.exec(
        r#"
        _G.__globals_test_data = {}
        local count = 0
        for k, v in pairs(_G) do
            if type(k) == 'string' and (k:match('^LE_') or k:match('^NUM_LE_')) then
                _G.__globals_test_data[k] = v
                count = count + 1
            end
        end
        assert(count > 1500, 'expected a populated global constant surface, got ' .. count)
        _G.__globals_test_expected = count + 1
        _G.__globals_test_enum = _G.Enum
        _G.__globals_test_passive_string = 'passive-string'
        _G.__globals_test_passive_table = { marker = 'passive-table' }
        _G.__globals_test_passive_number = 424242
        "#,
    )
    .expect("seed globals workload fixture");
}

fn global_surface_counts(env: &WowLuaEnv) -> (i64, i64) {
    let total: i64 = env
        .eval(
            r#"
            local n = 0
            for _ in pairs(_G) do n = n + 1 end
            return n
            "#,
        )
        .expect("count globals");
    let passive: i64 = env
        .eval(
            r#"
            local n = 0
            for _, v in pairs(_G) do
                local ty = type(v)
                if ty == 'string' or ty == 'table' or ty == 'number' then
                    n = n + 1
                end
            end
            return n
            "#,
        )
        .expect("count passive globals");
    (total, passive)
}

fn workload_stat(env: &WowLuaEnv, field: &str) -> i64 {
    env.eval(&format!("return _G.GlobalsWorkloadStats.{field}"))
        .expect("read workload stat")
}

#[test]
fn globals_workload_enumerates_every_global_with_passive_values() {
    let env = prefork_full_ui_preload::load_full_game_ui().expect("load full retail UI");
    prepare_globals_fixture(&env);
    let expected_checks: i64 = env
        .eval("return _G.__globals_test_expected")
        .expect("read expected globals check count");
    let directory = tempfile::tempdir().unwrap();
    let toc = create_workload_addon(directory.path());
    let loader = env.loader_env();
    let loaded = wow_ui_sim::loader::load_addon(&loader, &toc).expect("load workload addon");
    assert_eq!(loaded.lua_files, 1);
    let (total, passive) = global_surface_counts(&env);
    env.eval::<()>("__globals_workload_run()")
        .expect("run tainted globals workload");

    assert_eq!(workload_stat(&env, "firstSeen"), total);
    assert_eq!(workload_stat(&env, "secondSeen"), total);
    assert_eq!(workload_stat(&env, "passiveSeen"), passive);
    // Three marker globals are observed by both full scans.
    assert_eq!(workload_stat(&env, "markers"), 6);
    assert_eq!(workload_stat(&env, "checks"), expected_checks);
}

#[test]
fn next_cursor_is_not_reused_after_completed_traversal_and_rehash() {
    let env = WowLuaEnv::new().expect("lua env should initialize");
    let result: String = env
        .eval(
            r#"
            local t = { [true] = 1 }
            local k = next(t)
            if k ~= true then return "first" end
            if next(t, k) ~= nil then return "end" end
            t[false] = 2
            local nk, nv = next(t, true)
            if nk == true then return "stale" end
            if nk ~= nil and nv ~= 2 then return "value" end
            return "ok"
            "#,
        )
        .expect("run stale cursor probe");
    assert_eq!(result, "ok");
}

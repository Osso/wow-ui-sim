//! Regression coverage for the `globals()` builder workload under the runtime watchdog.

#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/prefork_full_ui_preload.rs"]
mod prefork_full_ui_preload;

use std::path::Path;
use std::time::Duration;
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
    for gk in pairs(genums) do
      if k:sub(1, #gk) == gk then
        tests[k] = tests[k] or function()
          error('missing, has value ' .. tostring(v))
        end
      end
    end
  end
  return tests
end

local frame = CreateFrame('Frame')
frame:RegisterEvent('PLAYER_LOGIN')
frame:SetScript('OnEvent', function()
  local tests = runGlobalsBuilder()
  local count = 0
  for _, check in pairs(tests) do
    check()
    count = count + 1
  end
  _G.GlobalsWorkloadChecks = count
end)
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
        seterrorhandler(function(err)
            _G.__globals_test_error = tostring(err)
        end)
        "#,
    )
    .expect("seed globals workload fixture");
}

#[test]
fn globals_workload_completes_under_runtime_watchdog() {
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

    env.set_script_watchdog_timeout_for_tests(Duration::from_millis(200));
    env.fire_event("PLAYER_LOGIN").expect("fire workload event");
    let error: Option<String> = env
        .eval("return _G.__globals_test_error")
        .expect("read workload error");
    let checks: Option<i64> = env
        .eval("return _G.GlobalsWorkloadChecks")
        .expect("read workload checks");
    assert_eq!(error, None);
    assert_eq!(checks, Some(expected_checks));
}

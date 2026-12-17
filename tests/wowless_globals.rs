//! Regression coverage for full `_G` enumeration and `next` cursor validity.

#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/prefork_full_ui_preload.rs"]
mod prefork_full_ui_preload;

use rilua::{LuaApi, Val};
use std::collections::HashSet;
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

local function markerObservation(k, v)
  if k == '__globals_test_passive_string' and v == 'passive-string' then
    return 1
  end
  if k == '__globals_test_passive_table' and type(v) == 'table' and v.marker == 'passive-table' then
    return 1
  end
  if k == '__globals_test_passive_number' and v == 424242 then
    return 1
  end
  return 0
end

local function isPassiveValue(v)
  local ty = type(v)
  return ty == 'string' or ty == 'table' or ty == 'number'
end

local function buildTests()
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
  return tests
end

local function scanFirstGlobals(tests)
  local genums, keys = {}, {}
  local seen, passive, markers = 0, 0, 0
  for k, v in pairs(_G) do
    seen = seen + 1
    keys[seen] = k
    markers = markers + markerObservation(k, v)
    if isPassiveValue(v) then
      passive = passive + 1
    end
    if k:sub(1, 7) == 'NUM_LE_' then
      genums[k:sub(5, -2)] = true
      tests[k] = tests[k] or function()
        error('missing, has value ' .. tostring(v))
      end
    end
  end
  return genums, keys, seen, passive, markers
end

local function addExceptionPrefixes(genums)
  local exceptions = {
    LE_EXPANSION = true,
    LE_GAME_ERR = true,
  }
  for k in pairs(exceptions) do
    genums[k] = true
  end
end

local function scanSecondGlobals(tests, genums)
  local keys = {}
  local seen, passive, markers = 0, 0, 0
  for k, v in pairs(_G) do
    seen = seen + 1
    keys[seen] = k
    markers = markers + markerObservation(k, v)
    if isPassiveValue(v) then
      passive = passive + 1
    end
    for gk in pairs(genums) do
      if k:sub(1, #gk) == gk then
        tests[k] = tests[k] or function()
          error('missing, has value ' .. tostring(v))
        end
      end
    end
  end
  return keys, seen, passive, markers
end

local function runGlobalsBuilder()
  local tests = buildTests()
  local genums, firstKeys, firstSeen, firstPassive, firstMarkers = scanFirstGlobals(tests)
  addExceptionPrefixes(genums)
  local secondKeys, secondSeen, secondPassive, secondMarkers = scanSecondGlobals(tests, genums)
  return tests, firstKeys, secondKeys, {
    firstSeen = firstSeen,
    secondSeen = secondSeen,
    firstPassive = firstPassive,
    secondPassive = secondPassive,
    firstMarkers = firstMarkers,
    secondMarkers = secondMarkers,
  }
end

_G.__globals_workload_run = function()
  local tests, firstKeys, secondKeys, stats = runGlobalsBuilder()
  local count = 0
  for _, check in pairs(tests) do
    check()
    count = count + 1
  end
  stats.checks = count
  _G.GlobalsWorkloadKeys = { first = firstKeys, second = secondKeys }
  _G.GlobalsWorkloadStats = stats
end
"#;

const NEXT_CURSOR_PROBE: &str = r#"
local t = { [true] = 1 }
local k, v = next(t)
if k ~= true or v ~= 1 then return "first" end
local ek, ev = next(t, k)
if ek ~= nil or ev ~= nil then return "completed" end
t[false] = 2
local nk, nv = next(t, true)
if nk ~= nil or nv ~= nil then return "completed-stale" end
local t2 = { [true] = 1 }
local k2, v2 = next(t2)
if k2 ~= true or v2 ~= 1 then return "fresh-first" end
t2[false] = 2
local lk, lv = next(t2, k2)
if lk ~= nil or lv ~= nil then return "live-rehash-stale" end
local fk, fv = next(t2, false)
if fk ~= true or fv ~= 1 then return "constant-continuation" end
return "ok"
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

fn value_key_label(state: &rilua::vm::state::LuaState, value: Val) -> String {
    match value {
        Val::Nil => "nil".to_owned(),
        Val::Bool(b) => format!("bool:{b}"),
        Val::Num(n) => format!("num:{:016x}", n.to_bits()),
        Val::Str(r) => format!("str:{:?}", state.gc.string_arena.get(r).map(|s| s.data())),
        other => format!("{other:?}"),
    }
}

fn is_passive_value(value: Val) -> bool {
    matches!(value, Val::Str(_) | Val::Table(_) | Val::Num(_))
}

fn raw_global_snapshot(env: &WowLuaEnv) -> (HashSet<String>, i64) {
    let lua = env.rilua();
    let state = lua.state();
    let table = state
        .gc
        .tables
        .get(state.global)
        .expect("global table present");
    let mut keys = HashSet::new();
    let mut passive = 0;
    for (index, value) in table.array_slice().iter().enumerate() {
        if !value.is_nil() {
            keys.insert(value_key_label(state, Val::Num((index + 1) as f64)));
            if is_passive_value(*value) {
                passive += 1;
            }
        }
    }
    for (key, value) in table.hash_entries() {
        if !value.is_nil() {
            keys.insert(value_key_label(state, key));
            if is_passive_value(value) {
                passive += 1;
            }
        }
    }
    (keys, passive)
}

fn lua_table_values(env: &WowLuaEnv, value: Val) -> Vec<Val> {
    let Val::Table(table_ref) = value else {
        panic!("expected Lua table");
    };
    let lua = env.rilua();
    let state = lua.state();
    let table = state.gc.tables.get(table_ref).expect("Lua table alive");
    let mut values: Vec<Val> = table
        .array_slice()
        .iter()
        .copied()
        .filter(|value| !value.is_nil())
        .collect();
    values.extend(
        table
            .hash_entries()
            .into_iter()
            .map(|(_, value)| value)
            .filter(|value| !value.is_nil()),
    );
    values
}

fn scan_key_labels(env: &WowLuaEnv, scan: &str) -> Vec<String> {
    let table: Val = env
        .eval(&format!("return GlobalsWorkloadKeys.{scan}"))
        .expect("read workload key table");
    let values = lua_table_values(env, table);
    let lua = env.rilua();
    let state = lua.state();
    values
        .iter()
        .map(|&value| value_key_label(state, value))
        .collect()
}

fn assert_scan_matches(env: &WowLuaEnv, scan: &str, reference: &HashSet<String>) {
    let labels = scan_key_labels(env, scan);
    let unique: HashSet<String> = labels.iter().cloned().collect();
    assert_eq!(labels.len(), unique.len(), "duplicate keys in {scan} scan");
    assert_eq!(
        &unique, reference,
        "{scan} scan key set differs from raw _G snapshot"
    );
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
    let (reference, passive) = raw_global_snapshot(&env);
    let total = reference.len() as i64;
    env.eval::<()>("__globals_workload_run()")
        .expect("run tainted globals workload");
    assert_scan_matches(&env, "first", &reference);
    assert_scan_matches(&env, "second", &reference);
    assert_eq!(workload_stat(&env, "firstSeen"), total);
    assert_eq!(workload_stat(&env, "secondSeen"), total);
    assert_eq!(workload_stat(&env, "firstPassive"), passive);
    assert_eq!(workload_stat(&env, "secondPassive"), passive);
    assert_eq!(workload_stat(&env, "firstMarkers"), 3);
    assert_eq!(workload_stat(&env, "secondMarkers"), 3);
    assert_eq!(workload_stat(&env, "checks"), expected_checks);
}

#[test]
fn next_cursor_is_not_reused_after_completed_traversal_and_rehash() {
    let env = WowLuaEnv::new().expect("lua env should initialize");
    let result: String = env.eval(NEXT_CURSOR_PROBE).expect("run stale cursor probe");
    assert_eq!(result, "ok");
}

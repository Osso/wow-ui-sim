//! Retail documented-API gap lane 90: `C_AddOnProfiler.MeasureCall`,
//! `C_AddOnProfiler.AddMeasuredCallEvent`, `GetCurrentGraphicsSetting`,
//! and `SetCurrentGraphicsSetting`.
//!
//! Profiler consumer: `BenchmarkUtil.RunBenchmark` in Blizzard_SharedXML
//! (`BenchmarkUtil.lua`, unconditional TOC line 27) calls
//! `C_AddOnProfiler.MeasureCall(benchmark.RunIteration, benchmark, ...)`
//! at line 43 and stores the first return as the iteration results.
//! Documented contract (AddOnProfilerDocumentation.lua): `MeasureCall`
//! returns `(results AddOnProfilerCallResults, returns ...)` where the
//! results struct carries `elapsedMilliseconds`, `elapsedTicks`,
//! `allocatedBytes`, `deallocatedBytes`, and `events` (an
//! `AddOnProfilerCallEvent` list with `name`, `allocatedBytes`,
//! `deallocatedBytes`, `elapsedMilliseconds`, `elapsedTicks`).
//! `AddMeasuredCallEvent(name)` records into any ongoing measured call
//! and does nothing outside one.
//!
//! Graphics consumer: the `TOGGLEGRAPHICSSETTINGS` binding in
//! Blizzard_FrameXML `Bindings_Standard.xml:1417-1428`, loaded on Retail
//! by `load_profile_game_bindings` (`src/loader/addon.rs`). When the
//! `RAIDsettingsEnabled` CVar is true it reads
//! `GetCurrentGraphicsSetting()`, flips between 0 and 1 via
//! `SetCurrentGraphicsSetting`, and posts a notice to `UIErrorsFrame`.
#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

const BENCHMARK_LUA: &str = r#"
    assert(BenchmarkUtil and BenchmarkUtil.RunBenchmark,
        "original BenchmarkUtil must load from Blizzard_SharedXML")
    assert(type(C_AddOnProfiler) == "table" and type(C_AddOnProfiler.MeasureCall) == "function",
        "MeasureCall must be registered")
    assert(type(C_AddOnProfiler.AddMeasuredCallEvent) == "function",
        "AddMeasuredCallEvent must be registered")

    local seen = {}
    local bench = Mixin({}, ScriptBenchmarkMixin)
    function bench:RunIteration(a, b)
        seen[#seen + 1] = { self_is_bench = (self == bench), a = a, b = b }
        C_AddOnProfiler.AddMeasuredCallEvent("alpha")
        C_AddOnProfiler.AddMeasuredCallEvent("beta")
        return "first", 42, true
    end
    function bench:OnIterationFinish(_iteration, _count, results)
        seen.finish_results = seen.finish_results or {}
        seen.finish_results[#seen.finish_results + 1] = results
    end

    local results = BenchmarkUtil.RunBenchmark(bench, 2, "x", "y")
    assert(#seen == 2, "RunIteration must run once per iteration")
    assert(seen[1].self_is_bench and seen[1].a == "x" and seen[1].b == "y",
        "MeasureCall must forward self and arguments")
    assert(type(results) == "table" and #results == 2,
        "RunBenchmark must store one result row per iteration")

    local row = results[1]
    assert(type(row) == "table", "iteration row must be a table")
    assert(type(row.elapsedMilliseconds) == "number" and row.elapsedMilliseconds >= 0,
        "elapsedMilliseconds must be a measured number")
    assert(type(row.elapsedTicks) == "number" and row.elapsedTicks >= 0,
        "elapsedTicks must be a measured number")
    assert(type(row.allocatedBytes) == "number" and row.allocatedBytes >= 0,
        "allocatedBytes must be a measured number")
    assert(type(row.deallocatedBytes) == "number" and row.deallocatedBytes >= 0,
        "deallocatedBytes must be a measured number")
    assert(type(row.events) == "table", "events must be a table")
    local names = {}
    for _, event in ipairs(row.events) do
        names[#names + 1] = event.name
        assert(type(event.elapsedMilliseconds) == "number" and event.elapsedMilliseconds >= 0,
            "event elapsedMilliseconds must be measured")
        assert(type(event.elapsedTicks) == "number" and event.elapsedTicks >= 0,
            "event elapsedTicks must be measured")
        assert(type(event.allocatedBytes) == "number" and event.allocatedBytes >= 0,
            "event allocatedBytes must be measured")
        assert(type(event.deallocatedBytes) == "number" and event.deallocatedBytes >= 0,
            "event deallocatedBytes must be measured")
    end
    assert(names[1] == "alpha" and names[2] == "beta",
        "events must record both measured calls in order")
    assert(seen.finish_results[1] == row and seen.finish_results[2] == results[2],
        "OnIterationFinish must receive each measured results row")

    local direct, r1, r2, r3 = C_AddOnProfiler.MeasureCall(
        function() return "first", 42, true end)
    assert(type(direct) == "table" and direct.elapsedMilliseconds >= 0,
        "direct MeasureCall must return a results table")
    assert(r1 == "first" and r2 == 42 and r3 == true,
        "MeasureCall must forward the wrapped returns after results")

    C_AddOnProfiler.AddMeasuredCallEvent("outside")
    local quiet = C_AddOnProfiler.MeasureCall(function() return 1 end)
    assert(#quiet.events == 0,
        "events recorded outside a measured call must not leak into the next call")

    local ok, err = pcall(C_AddOnProfiler.MeasureCall, function() error("boom") end)
    assert(not ok and tostring(err):find("boom", 1, true),
        "wrapped errors must propagate unchanged")
    local after = C_AddOnProfiler.MeasureCall(function() return 7 end)
    assert(#after.events == 0, "a failed call must not leave stale events behind")
"#;

#[test]
fn measure_call_drives_original_benchmark_consumer() {
    let env = crate::common::panel_fixtures::setup_env();
    crate::common::panel_fixtures::clear_recorded_lua_errors(&env);
    env.exec(BENCHMARK_LUA).unwrap();
    let errors = crate::common::panel_fixtures::recorded_lua_errors(&env);
    assert!(errors.is_empty(), "lua errors: {errors:?}");
}

const GRAPHICS_LUA: &str = r#"
    assert(type(GetCurrentGraphicsSetting) == "function",
        "GetCurrentGraphicsSetting must be registered")
    assert(type(SetCurrentGraphicsSetting) == "function",
        "SetCurrentGraphicsSetting must be registered")

    -- Falsification 1: a no-op setter leaves the stored setting untouched.
    local real_set = SetCurrentGraphicsSetting
    SetCurrentGraphicsSetting = function() end
    local before = GetCurrentGraphicsSetting()
    SetCurrentGraphicsSetting(1 - before)
    assert(GetCurrentGraphicsSetting() == before,
        "no-op setter must not move the stored setting")
    SetCurrentGraphicsSetting = real_set

    -- Falsification 2: a constant getter fails. With the getter pinned
    -- the consumer would always take the same branch; the stored value
    -- must instead round-trip both directions.
    SetCurrentGraphicsSetting(1)
    assert(GetCurrentGraphicsSetting() == 1, "setting must read back 1")
    SetCurrentGraphicsSetting(0)
    assert(GetCurrentGraphicsSetting() == 0, "setting must read back 0")

    -- Out-of-domain writes and reads are rejected without mutation.
    assert(not pcall(SetCurrentGraphicsSetting, 2),
        "setting 2 must be rejected")
    assert(not pcall(SetCurrentGraphicsSetting, -1),
        "setting -1 must be rejected")
    assert(GetCurrentGraphicsSetting() == 0,
        "rejected writes must not move the stored setting")
"#;

#[test]
fn graphics_setting_round_trips_and_rejects_out_of_domain() {
    let env = crate::common::panel_fixtures::setup_env();
    crate::common::panel_fixtures::clear_recorded_lua_errors(&env);
    env.exec(GRAPHICS_LUA).unwrap();
    let errors = crate::common::panel_fixtures::recorded_lua_errors(&env);
    assert!(errors.is_empty(), "lua errors: {errors:?}");
}

#[test]
fn toggle_graphics_binding_uses_original_consumer() {
    let env = crate::common::panel_fixtures::setup_env();
    // The binding body reads its notices from generated global strings
    // that the panel fixture does not load; supply sentinels so the
    // posted text proves which branch the original body took.
    env.exec("GRAPHICS_SETTING_RAID_NOTICE = 'raid-notice'; GRAPHICS_SETTING_NORMAL_NOTICE = 'normal-notice'")
        .unwrap();
    crate::common::panel_fixtures::clear_recorded_lua_errors(&env);
    env.exec(
        r#"
        assert(type(GetCurrentGraphicsSetting) == "function"
            and type(SetCurrentGraphicsSetting) == "function",
            "graphics setting pair must be registered")
        assert(UIErrorsFrame, "UIErrorsFrame must load")
        assert(SetBinding("F12", "TOGGLEGRAPHICSSETTINGS"),
            "test key must bind to the original action")
        assert(GetBindingAction("F12") == "TOGGLEGRAPHICSSETTINGS")

        __graphics_notices = {}
        hooksecurefunc(UIErrorsFrame, "AddMessage", function(_, text)
            __graphics_notices[#__graphics_notices + 1] = text
        end)

        SetCVar("RAIDsettingsEnabled", "1")
        SetCurrentGraphicsSetting(0)
        "#,
    )
    .unwrap();
    env.send_key_press("F12", None).unwrap();
    let (setting, notices): (f64, f64) = env
        .eval("return GetCurrentGraphicsSetting(), #__graphics_notices")
        .unwrap();
    assert_eq!((setting, notices), (1.0, 1.0));
    let first: String = env
        .eval("return __graphics_notices[1]")
        .unwrap();
    assert_eq!(first, "raid-notice");
    env.send_key_press("F12", None).unwrap();
    let (setting, second): (f64, String) = env
        .eval("return GetCurrentGraphicsSetting(), __graphics_notices[2]")
        .unwrap();
    assert_eq!((setting, second.as_str()), (0.0, "normal-notice"));
    // Falsification: with the gate CVar off the original binding body
    // must not touch the setting at all.
    env.exec("SetCVar('RAIDsettingsEnabled', '0')").unwrap();
    env.send_key_press("F12", None).unwrap();
    let (setting, notices): (f64, f64) = env
        .eval("return GetCurrentGraphicsSetting(), #__graphics_notices")
        .unwrap();
    assert_eq!((setting, notices), (0.0, 2.0));
    let errors = crate::common::panel_fixtures::recorded_lua_errors(&env);
    assert!(errors.is_empty(), "lua errors: {errors:?}");
}

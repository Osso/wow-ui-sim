//! `self-test` subcommand: run Wowless tests headlessly and report results to terminal.

use crate::lua_api::WowLuaEnv;
use crate::lua_errors::restore_stdout;
use crate::startup::{
    fire_one_on_update_tick, fire_startup_events_headless, process_frame_timers,
    process_pending_timers,
};
use sim_loading::self_test::AUGMENT_WOWLESS_DATA_LUA;
use sim_loading::self_test::FAILURES_TO_JSON_LUA;
use sim_loading::self_test::absent_methods_lua;
use sim_loading::self_test::build_category_filter_lua;

/// Flush Lua print() output from console_output to stderr.
fn flush_console(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    let n = state.console_output.len();
    if n > 0 {
        eprintln!("[flush] draining {n} console lines");
    }
    for line in state.console_output.drain(..) {
        eprintln!("{line}");
    }
}

/// Check if WowlessTestsDone is true in Lua globals.
fn tests_done(env: &WowLuaEnv) -> bool {
    env.eval("WowlessTestsDone or false").unwrap_or(false)
}

/// Inject Lua tracker that exposes test progress via `__wowsim_progress` global.
fn inject_progress_tracker(env: &WowLuaEnv) {
    let _ = env.exec(
        r#"
        __wowsim_progress = { phase = "waiting", categories = {} }
        local prog = __wowsim_progress
        -- Track new top-level failure categories as they appear
        setmetatable(WowlessTestFailures, {
            __newindex = function(t, k, v)
                rawset(t, k, v)
                prog.categories[k] = true
            end,
        })
        "#,
    );
}

/// Query current failure category names from Lua.
fn failure_categories(env: &WowLuaEnv) -> Vec<String> {
    let csv: String = env
        .eval(
            r#"
            local parts = {}
            if WowlessTestFailures then
                for k in pairs(WowlessTestFailures) do parts[#parts+1] = tostring(k) end
            end
            table.sort(parts)
            return table.concat(parts, ",")
            "#,
        )
        .unwrap_or_default();
    if csv.is_empty() {
        Vec::new()
    } else {
        csv.split(',').map(String::from).collect()
    }
}

/// Count top-level failure keys and console lines pending.
fn tick_debug(env: &WowLuaEnv) -> String {
    let console_n = env.state().borrow().console_output.len();
    let fail_n: i64 = env
        .eval("local n=0; for _ in pairs(WowlessTestFailures or {}) do n=n+1 end; return n")
        .unwrap_or(0);
    format!("console={console_n} failures={fail_n}")
}

/// Run one tick: fire timers, then OnUpdate, return (errors_before, errors_after, duration).
fn run_one_tick(env: &WowLuaEnv) -> (usize, usize, std::time::Duration) {
    let before = env.state().borrow().lua_errors.len();
    let t0 = std::time::Instant::now();
    process_frame_timers(env);
    if let Err(e) = env.fire_on_update(0.040) {
        eprintln!("[OnUpdate tick] error: {e}");
    }
    (before, env.state().borrow().lua_errors.len(), t0.elapsed())
}

/// Report new failure categories that appeared this tick.
fn report_new_failures(env: &WowLuaEnv, tick: u32, prev: &mut Vec<String>) {
    let cats = failure_categories(env);
    if cats != *prev {
        for cat in &cats {
            if !prev.contains(cat) {
                eprintln!("[tick {tick}] FAIL: {cat}");
            }
        }
        *prev = cats;
    }
}

/// Loop OnUpdate ticks until Wowless completes or appears stuck.
/// Returns true if tests completed, false if timed out / stuck.
fn poll_until_done(env: &WowLuaEnv, max_ticks: u32) -> bool {
    inject_progress_tracker(env);
    let wall = std::time::Instant::now();
    let mut idle_ticks: u32 = 0;
    let mut prev_errors: usize = 0;
    let mut prev_cats: Vec<String> = Vec::new();

    for tick in 0..max_ticks {
        flush_console(env);
        if tests_done(env) {
            return true;
        }

        let (before, after, dur) = run_one_tick(env);
        if tick < 5 || tick % 10 == 0 {
            eprintln!(
                "[tick {tick}] {dur:.1?} {} errors={after} wall={:.1?}",
                tick_debug(env),
                wall.elapsed()
            );
        }

        idle_ticks = if after == prev_errors && after == before {
            idle_ticks + 1
        } else {
            0
        };
        prev_errors = after;
        report_new_failures(env, tick, &mut prev_cats);

        if idle_ticks >= 500 {
            eprintln!("Wowless tests appear stuck (500 idle ticks at tick {tick}), stopping");
            return false;
        }
    }
    false
}

fn print_failures(env: &WowLuaEnv) {
    let json: String = env
        .eval(FAILURES_TO_JSON_LUA)
        .unwrap_or_else(|_| "{}".to_string());
    println!("{json}");
}

/// Run Wowless tests headlessly, printing output to stderr and failures as JSON to stdout.
///
/// Exit codes: 0 = pass, 1 = failures, 2 = timeout.
/// Debug: verify A_Print works and report test readiness.
fn debug_print(env: &WowLuaEnv) {
    let _ = env.exec("A_Print('[self-test] A_Print works')");
    flush_console(env);
    eprintln!("[self-test] WowlessTestsDone = {:?}", tests_done(env));
}

/// Set `__wowsim_test_filter` Lua global to restrict which categories run.
///
/// Format: comma-separated, dot for sub-categories.
/// Examples: `"generated.globalApis,luaobjects"`, `"generated"` (all sub-cats).
/// Must be called before `run_headless_startup` so the filter is active
/// when the test iterator first runs during OnUpdate ticks.
pub fn inject_category_filter(env: &WowLuaEnv, categories: &str) {
    let lua_code = build_category_filter_lua(categories);
    eprintln!("[self-test] category filter: {categories}");
    if let Err(e) = env.exec(&lua_code) {
        eprintln!("[self-test] failed to set category filter: {e}");
    }
}

/// Augment WowlessData with extra stubs not defined in wowless YAML.
///
/// Our sim registers C functions (stubs) that WowlessData doesn't know about.
/// The `~cfuncs` test expects every C function to have a "true name" via `cfuncs.add`,
/// which only runs in `checkCFunc` (created by `mkftests` for functions in WowlessData).
/// Unknown functions only get `cfuncs.addAlias` → "no true name" failure.
///
/// This scans all namespaces and globals, adding missing C functions to WowlessData
/// so the test generates proper `checkCFunc` entries for them.
fn augment_wowless_data(env: &WowLuaEnv) {
    let result = env.exec(&format!(
        "{}{AUGMENT_WOWLESS_DATA_LUA}",
        absent_methods_lua()
    ));
    if let Err(e) = result {
        eprintln!("[self-test] WowlessData augmentation error: {e}");
    }
}

/// Self-test startup: fire events, augment WowlessData, then OnUpdate ticks.
///
/// Unlike `run_headless_startup`, injects WowlessData augmentation BEFORE any
/// OnUpdate ticks fire, so the test suite sees augmented data from the start.
pub fn run_startup(env: &WowLuaEnv) {
    fire_startup_events_headless(env);
    env.state().borrow_mut().widgets.rebuild_anchor_index();
    process_pending_timers(env);
    augment_wowless_data(env);
    fire_one_on_update_tick(env);
    settle_extra_ticks(env);
}

fn settle_extra_ticks(env: &WowLuaEnv) {
    std::thread::sleep(std::time::Duration::from_secs(2));
    for _ in 0..3 {
        env.state().borrow_mut().ensure_heartbeat_layout_rects();
        process_frame_timers(env);
        fire_one_on_update_tick(env);
    }
}

/// Override debugprofilestop with a C function returning 0, disabling the
/// test runner's per-tick time budget so it processes all sync tests in one tick.
fn override_debugprofilestop(env: &WowLuaEnv) {
    let _ = env.exec("function debugprofilestop() return 0 end");
}

pub fn run_test(
    env: &WowLuaEnv,
    max_ticks: u32,
    exec_lua: Option<&str>,
    exec_lua_secure: bool,
    saved_stdout: Option<i32>,
) {
    if let Some(code) = exec_lua
        && let Err(e) = env.exec_maybe_secure(code, exec_lua_secure)
    {
        eprintln!("[exec-lua] error: {e}");
    }

    override_debugprofilestop(env);
    // Strip non-Wowless OnUpdate handlers to avoid slow ticks from Blizzard addons.
    env.state()
        .borrow_mut()
        .retain_on_update_for_addon("Wowless");
    debug_print(env);

    let completed = poll_until_done(env, max_ticks);
    flush_console(env);

    if !completed {
        eprintln!("Wowless tests did not complete within {max_ticks} ticks");
    }

    restore_stdout(saved_stdout);
    report_results(env, completed);
}

fn report_results(env: &WowLuaEnv, completed: bool) {
    let has_failures: bool = env
        .eval("next(WowlessTestFailures) ~= nil")
        .unwrap_or(false);
    if has_failures {
        print_failures(env);
        std::process::exit(1);
    }
    if !completed {
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::build_category_filter_lua;

    #[test]
    fn category_filter_lua_marks_top_level_category_true() {
        let lua_code = build_category_filter_lua("generated");

        assert_eq!(
            lua_code,
            "__wowsim_test_filter = {\n  [\"generated\"] = true,\n}\n"
        );
    }

    #[test]
    fn category_filter_lua_groups_subcategories() {
        let lua_code =
            build_category_filter_lua("generated.globalApis, luaobjects, generated.enums");

        assert_eq!(
            lua_code,
            concat!(
                "__wowsim_test_filter = {\n",
                "  [\"generated\"] = { [\"globalApis\"] = true, [\"enums\"] = true, },\n",
                "  [\"luaobjects\"] = true,\n",
                "}\n",
            )
        );
    }

    #[test]
    fn category_filter_lua_ignores_empty_entries() {
        let lua_code = build_category_filter_lua(" , generated.globalApis, ");

        assert_eq!(
            lua_code,
            "__wowsim_test_filter = {\n  [\"generated\"] = { [\"globalApis\"] = true, },\n}\n"
        );
    }

    #[cfg(not(feature = "client-wrath"))]
    const SMALL_WOWLESS_DATA: &str = r#"
        A_Print = A_Print or function() end
        WowlessTestFailures = {}
        WowlessData = {
            product = 'test', NamespaceApis = {}, GlobalApis = {}, Config = { addon = {} },
            UIObjectApis = {
                Alpha = { isa = {}, methods = { Play = true, SetSmoothProgress = true, NoSuchMethod = true } },
                Rotation = { isa = {}, methods = { Play = true } },
            },
        }
    "#;

    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn step_6_removes_only_the_known_absent_methods() {
        let env = crate::lua_api::WowLuaEnv::new().unwrap();
        env.exec(SMALL_WOWLESS_DATA).unwrap();
        super::augment_wowless_data(&env);
        env.exec(
            r#"
            local alpha = WowlessData.UIObjectApis.Alpha.methods
            assert(alpha.Play and not alpha.SetSmoothProgress, 'a known absent method is not expected')
            assert(alpha.NoSuchMethod, 'an unknown absent method stays expected and fails')
            assert(not alpha.GetToAlpha, 'a method that the data does not list is not added')
            local outdated = WowlessTestFailures['outdated absent methods']
            assert(outdated['Rotation:SetSmoothProgress'], 'an outdated row fails')
            assert(not outdated['Alpha:SetSmoothProgress'])
            "#,
        )
        .unwrap();
    }
}

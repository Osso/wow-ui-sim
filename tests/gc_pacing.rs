//! Per-tick GC pacing keeps the steady-state Lua heap bounded without a
//! forced full collection. See `docs/specs/gc-pacing.md`.

use wow_ui_sim::lua_api::WowLuaEnv;

const WORKLOAD: &str = r#"
        GcPacingCounter = 0
        local frame = CreateFrame("Frame")
        frame:SetScript("OnUpdate", function()
            local chunk = {}
            for i = 1, 512 do
                local t = {}
                t[i] = string.rep("x", 128)
                chunk[i] = t
            end
            GcPacingCounter = GcPacingCounter + 1
        end)
        "#;

fn heap_kib(env: &WowLuaEnv) -> f64 {
    env.eval("return collectgarbage('count')").unwrap()
}

fn fire_ticks(env: &WowLuaEnv, ticks: u32) {
    for _ in 0..ticks {
        env.fire_on_update(0.016).unwrap();
    }
}

#[test]
fn gc_pacing_bounds_heap_under_per_tick_garbage() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(WORKLOAD).unwrap();
    // Baseline after a forced sweep: bounded by live data only.
    env.gc_collect();
    let baseline: f64 = heap_kib(&env);
    assert!(
        baseline < 8192.0,
        "baseline heap {baseline} KiB is not live-only"
    );
    fire_ticks(&env, 120);
    let warm: f64 = heap_kib(&env);
    fire_ticks(&env, 120);
    let counter: f64 = env.eval("return GcPacingCounter").unwrap();
    assert_eq!(counter, 240.0, "OnUpdate ticks that ran the workload");
    let after: f64 = heap_kib(&env);
    assert!(
        after < warm + 4096.0,
        "second window grew: warm {warm} KiB, after {after} KiB (baseline {baseline} KiB)"
    );
}

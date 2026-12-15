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

const ERROR_WORKLOAD: &str = r#"
        GcErrorFrame = CreateFrame("Frame")
        GcErrorFrame:SetScript("OnUpdate", function()
            local s = ""
            for i = 1, 64 do s = s .. i end
        end)
        GcErrorGarbage = {}
        GcErrorSeq = 0
        function MakeGarbage()
            local t = {}
            for i = 1, 512 do
                GcErrorSeq = GcErrorSeq + 1
                t[i] = tostring(GcErrorSeq) .. string.rep("x", 1024)
            end
            return t
        end
        "#;

fn garbage_blocks(env: &WowLuaEnv, blocks: u32) {
    env.exec(&format!(
        "for _ = 1, {blocks} do GcErrorGarbage[#GcErrorGarbage + 1] = MakeGarbage() end"
    ))
    .unwrap();
}

#[test]
fn gc_restarts_after_onupdate_mode_error() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(ERROR_WORKLOAD).unwrap();
    env.gc_collect();
    env.exec("GcErrorFrame.__onUpdateMode = 99").unwrap();
    let err = env.fire_on_update(0.016).unwrap_err();
    assert!(
        format!("{err}").contains("OnUpdateMode"),
        "failing tick error: {err}"
    );
    let baseline: f64 = heap_kib(&env);
    garbage_blocks(&env, 4);
    let bloated: f64 = heap_kib(&env);
    assert!(
        bloated > baseline + 1024.0,
        "garbage window too small: baseline {baseline} KiB, bloated {bloated} KiB"
    );
    env.exec("GcErrorFrame.__onUpdateMode = 4").unwrap();
    // The blocks are reachable, so drop them; ticks alone (no forced
    // collection) must then reclaim them once auto-GC is running again.
    // The handler allocates a little per tick, so VM gc_check
    // checkpoints fire throughout the window.
    env.exec("GcErrorGarbage = {}").unwrap();
    fire_ticks(&env, 240);
    let after: f64 = heap_kib(&env);
    assert!(
        after < baseline + 1024.0,
        "GC stayed stopped after tick error: baseline {baseline} KiB, bloated {bloated} KiB, after {after} KiB"
    );
}

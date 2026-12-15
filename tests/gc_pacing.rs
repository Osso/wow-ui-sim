//! Per-tick GC pacing keeps the steady-state Lua heap bounded without a
//! forced full collection. See `docs/specs/gc-pacing.md`.

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn gc_pacing_bounds_heap_under_per_tick_garbage() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local frame = CreateFrame("Frame")
        frame:SetScript("OnUpdate", function()
            local chunk = {}
            for i = 1, 512 do
                local t = {}
                t[i] = string.rep("x", 128)
                chunk[i] = t
            end
        end)
        "#,
    )
    .unwrap();
    // Baseline after a forced sweep: bounded by live data only.
    env.gc_collect();
    let baseline: f64 = env.eval("return collectgarbage('count')").unwrap();
    for _ in 0..240 {
        env.fire_on_update(0.016).unwrap();
    }
    let after: f64 = env.eval("return collectgarbage('count')").unwrap();
    assert!(
        after < baseline + 8192.0,
        "heap after 240 garbage ticks: {after} KiB (baseline {baseline} KiB)"
    );
}

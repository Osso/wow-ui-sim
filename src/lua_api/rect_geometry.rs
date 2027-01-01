pub use sim_frames::lua_api::rect_geometry::register_rect_methods_on_table;
#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    const CHAIN_SCRIPT: &str = r#"
        local previous = UIParent
        for index = 1, 12 do
            local frame = CreateFrame('Frame', nil, UIParent)
            frame:SetAllPoints(previous)
            previous = frame
        end
        ChainedTarget = previous
        assert(ChainedTarget:GetRect())
    "#;

    const RESIZE_PROBE_SCRIPT: &str = r#"
        local a = CreateFrame('Frame', nil, UIParent)
        a:SetPoint('TOPLEFT', UIParent, 'TOPLEFT')
        a:SetSize(100, 20)
        local b = CreateFrame('Frame', nil, UIParent)
        b:SetAllPoints(a)
        local c = CreateFrame('Frame', nil, UIParent)
        c:SetAllPoints(b)
        assert(c:GetWidth() == 100)
        a:SetWidth(200)
        assert(a:GetWidth() == 200)
        ResizeProbe = c
    "#;

    fn query_counts(env: &WowLuaEnv) -> (u64, u64, u64) {
        let sim = env.state().borrow();
        (
            sim.geometry_layout_computations.get(),
            sim.geometry_pending_scans.get(),
            sim.geometry_resolver_visits.get(),
        )
    }

    fn exec_counts(env: &WowLuaEnv, script: &str) -> (u64, u64, u64) {
        let before = query_counts(env);
        env.exec(script).unwrap();
        let after = query_counts(env);
        (after.0 - before.0, after.1 - before.1, after.2 - before.2)
    }

    #[test]
    fn clean_transitive_anchor_query_visits_each_target_once() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(CHAIN_SCRIPT).unwrap();
        let scripts = [
            "assert(ChainedTarget:IsMouseOver() == false)",
            "assert(select(3, ChainedTarget:GetBoundsRect()) > 0)",
            "assert(ChainedTarget:GetRect())",
        ];
        for script in scripts {
            let (computations, scans, visits) = exec_counts(&env, script);
            assert_eq!(computations, 0, "clean read computes no layout: {script}");
            assert_eq!(scans, 1, "pending scans: {script}");
            assert_eq!(visits, 0, "clean read resolves no target: {script}");
        }
        let (_, scans, _) = exec_counts(
            &env,
            "ChainedTarget:SetWidth(321); assert(ChainedTarget:IsMouseOver() == false)",
        );
        assert_eq!(scans, 1, "edited query scans pending work once");
    }

    #[test]
    fn edited_transitive_anchor_query_uses_single_pending_scan() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(RESIZE_PROBE_SCRIPT).unwrap();
        let before = query_counts(&env);
        let width: f64 = env
            .eval("return (select(3, ResizeProbe:GetBoundsRect()))")
            .unwrap();
        let after = query_counts(&env);
        assert_eq!(width, 200.0);
        assert_eq!(after.1 - before.1, 1, "edited query runs one pending scan");
    }
}

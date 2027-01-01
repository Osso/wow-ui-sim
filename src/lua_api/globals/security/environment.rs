#[cfg(test)]
mod tests {
    const ENVIRONMENT_SWAP_SETUP: &str = r##"
            local globalEnv = GetGlobalEnvironment()
            globalEnv.CapturedSecureEnv = GetCurrentEnvironment()
            globalEnv.BeforeSwapWasSecure = globalEnv.CapturedSecureEnv ~= globalEnv
            SwapToGlobalEnvironmentReturnCount = select("#", SwapToGlobalEnvironment())
            AfterSwapIsGlobal = GetCurrentEnvironment() == GetGlobalEnvironment()
            SwapProbeValue = "global-after-swap"
            "##;
    const ENVIRONMENT_SWAP_PROBE: &str = r#"
                return BeforeSwapWasSecure,
                       AfterSwapIsGlobal,
                       rawget(_G, "SwapToGlobalEnvironmentReturnCount"),
                       tostring(rawget(_G, "SwapProbeValue")),
                       tostring(rawget(CapturedSecureEnv, "SwapProbeValue"))
                "#;
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn environment_helpers_track_and_swap_caller_environment() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec_rilua_secure(ENVIRONMENT_SWAP_SETUP)
            .expect("secure chunk should execute");
        let (before_was_secure, after_is_global, return_count, global_value, secure_value): (
            bool,
            bool,
            i64,
            String,
            String,
        ) = env
            .eval(ENVIRONMENT_SWAP_PROBE)
            .expect("probe result should evaluate");
        assert!(before_was_secure);
        assert!(after_is_global);
        assert_eq!(return_count, 0);
        assert_eq!(global_value, "global-after-swap");
        assert_eq!(secure_value, "nil");
    }

    #[test]
    fn a_tainted_caller_cannot_swap_its_environment() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            local function swap()
                local ok, message = pcall(SwapToGlobalEnvironment)
                assert(not ok)
                assert(message:find("cannot modify function environment from a tainted context", 1, true), message)
            end
            debug.setobjecttaint(swap, "EnvironmentProbe")
            swap()
            "#,
        )
        .expect("the tainted call should be refused");
    }
}

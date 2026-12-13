//! Modeled limits: fresh tables from modeled CVar storage (R88bn values).
//! VERIFIED native identity (keepmodels86 answer:11-12): stored tick
//! globals with ticks*1000/frequency conversion; tick defaults UNKNOWN
//! in the searched trees. Tick globals are unmodeled here.
//!
//! The getter is published only for the retail-12-1-5 epoch (Retail and
//! PTR). Retail and PTR register the four CVar defaults; Forever does
//! not register the getter (see wowforever-missing.txt). The CVar
//! registration test in src/cvars.rs must agree with this file.
use crate::lua_api::WowLuaEnv;

#[cfg(feature = "retail-12-1-5")]
#[test]
fn script_throttle_mock_returns_exact_fresh_tables() {
    let env = WowLuaEnv::new().unwrap();
    for _ in 0..2 {
        env.exec(
            r#"
            assert(type(rawget(_G, "GetScriptBucketThrottleLimits")) == "function")
            assert(select('#', GetScriptBucketThrottleLimits()) == 1)
            local first = GetScriptBucketThrottleLimits()
            local second = GetScriptBucketThrottleLimits()
            assert(type(first) == "table" and type(second) == "table")
            assert(not rawequal(first, second))
            local expected = {
                luaScriptBucketThrottleMaxMsPerSecondNormal = 800,
                luaScriptBucketThrottleMaxMsPerSecondRestricted = 500,
                luaScriptBucketThrottleMaxMsBurstNormal = 20000,
                luaScriptBucketThrottleMaxMsBurstRestricted = 1000,
            }
            local count = 0
            for key, value in pairs(first) do
                assert(expected[key] ~= nil, "unexpected key: " .. tostring(key))
                assert(type(value) == "number" and value == expected[key])
                count = count + 1
            end
            assert(count == 4)
            for key, value in pairs(expected) do
                first[key] = 123
                assert(type(second[key]) == "number" and second[key] == value)
                assert(GetScriptBucketThrottleLimits()[key] == value)
            end
            first.extra = true
            assert(second.extra == nil and GetScriptBucketThrottleLimits().extra == nil)
            "#,
        )
        .unwrap();
        crate::ptr::compat_bootstrap::apply_post_load(&env);
    }
}

#[cfg(not(feature = "retail-12-1-5"))]
#[test]
fn script_throttle_mock_preserves_retail_absence() {
    let env = WowLuaEnv::new().unwrap();
    for _ in 0..2 {
        env.exec(
            r#"
            assert(rawget(_G, "GetScriptBucketThrottleLimits") == nil)
            assert(GetScriptBucketThrottleLimits == nil)
            assert(rawget(_G, "GetScriptBucketThrottleLimits") == nil)
            "#,
        )
        .unwrap();
        crate::ptr::compat_bootstrap::apply_post_load(&env);
    }
}

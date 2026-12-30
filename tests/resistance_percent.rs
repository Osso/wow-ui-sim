//! `ResistancePercent`: the formula in binary32 and the argument errors of each client.

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-wrath")]
#[test]
fn wrath_does_not_have_the_function() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("assert(rawget(_G, 'ResistancePercent') == nil)")
        .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
mod published {
    use super::*;

    const CHECK: &str = r#"
        function checkPercent(resistance, level, expected)
            assert(select('#', ResistancePercent(resistance, level)) == 1)
            local actual = ResistancePercent(resistance, level)
            assert(math.abs(actual - expected) < 0.001,
                resistance .. ' at ' .. level .. ': ' .. actual .. ' not ' .. expected)
        end
        function checkError(expected, ...)
            local ok, message = pcall(ResistancePercent, ...)
            assert(not ok and tostring(message):find(expected, 1, true),
                'expected ' .. expected .. ', got ' .. tostring(message))
        end
    "#;

    fn env() -> WowLuaEnv {
        let env = WowLuaEnv::new().unwrap();
        env.exec(CHECK).unwrap();
        env
    }

    #[test]
    fn the_constant_follows_the_caster_level() {
        env()
            .exec(
                r#"
                checkPercent(100, 90, 10.8108)
                checkPercent(100, 19, 66.6667)
                checkPercent(100, 20, 66.6667)
                checkPercent(100, 21, 65.5738)
                checkPercent(100, 60, 40)
                checkPercent(100, 61, 41.0678)
                checkPercent(100, 60.9, 40)
                checkPercent(100, 0, 66.6667)
                checkPercent(100, -5, 66.6667)
                checkPercent('100', '60', 40)
                "#,
            )
            .unwrap();
    }

    #[test]
    fn the_share_has_the_cap_75_and_no_floor() {
        env()
            .exec(
                r#"
                checkPercent(150, 1, 75)
                checkPercent(10000, 90, 75)
                checkPercent(0, 90, 0)
                checkPercent(-25, 10, -100)
                checkPercent(-50, 10, -5000)
                checkPercent(-100, 10, 75)
                "#,
            )
            .unwrap();
    }

    #[test]
    fn the_result_is_the_binary32_value() {
        let value: f64 = env().eval("return ResistancePercent(100, 90)").unwrap();
        assert_eq!(value, f64::from(100.0_f32 * (100.0_f32 / 925.0_f32)));
    }

    #[cfg(any(
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    #[test]
    fn classic_argument_errors() {
        env()
            .exec(
                r#"
                local usage = 'Usage: ResistancePercent(resistance, casterLevel)'
                checkError(usage)
                checkError(usage, 100)
                checkError(usage, nil, 60)
                checkError(usage, 'high', 60)
                checkError(usage, 100, {})
                local overflow = 'integer overflow attempting to store '
                checkError(overflow .. '3000000000.000000', 100, 3000000000)
                checkError(overflow .. 'nan', 100, math.abs(0/0))
                checkError(overflow .. '-nan', 100, -math.abs(0/0))
                checkError(overflow, 100, math.huge)
                checkPercent(math.huge, 60, 75)
                checkPercent(0/0, 60, 75)
                "#,
            )
            .unwrap();
    }

    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    #[test]
    fn modern_argument_errors() {
        env()
            .exec(
                r#"
                local usage = 'Usage: local result = ResistancePercent(resistance, casterLevel)'
                local finite = 'must be a finite number - ' .. usage
                local float = 'outside of expected range -3.402823e+38 to 3.402823e+38 - ' .. usage
                local int32 = 'outside of expected range -2147483648 to 2147483647 - ' .. usage
                checkError(usage)
                checkError(usage, 100)
                checkError(usage, nil, 60)
                checkError(finite, 0/0, 60)
                checkError(int32, 100, math.huge)
                checkError(float, 'high', 60)
                checkError(float, 1e39, 60)
                checkError(int32, 100, {})
                checkError(int32, 100, 3000000000)
                "#,
            )
            .unwrap();
    }
}

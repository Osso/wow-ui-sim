#[cfg(all(feature = "client-wowforever", test))]
use sim_base::lua_api::globals::lua_duration_object::core::read_slots;
#[cfg(all(test, feature = "client-wowforever"))]
mod tests {
    use super::read_slots;
    use crate::lua_api::WowLuaEnv;
    use rilua::table_security::{is_secret_value, unwrap_secret};
    use rilua::{LuaApiMut, Val};

    fn run(env: &WowLuaEnv, code: &str) {
        env.exec(code).unwrap();
    }

    fn assert_slot_values(env: &WowLuaEnv, name: &str, expected: [f64; 3], secret: bool) {
        let mut lua = env.lua.borrow_mut();
        let state = lua.state_mut();
        let duration = crate::c_api::global_val(state, name);
        let slots = read_slots(state, duration);
        for (slot, expected) in slots.into_iter().zip(expected) {
            assert_eq!(is_secret_value(state, slot), secret, "{name}: secrecy");
            let Ok(Val::Num(value)) = unwrap_secret(state, slot) else {
                panic!("{name}: expected numeric timing slot");
            };
            assert_eq!(value, expected, "{name}: timing value");
        }
    }

    #[test]
    fn duration_secret_timing_protects_each_slot() {
        let env = WowLuaEnv::new().unwrap();
        run(
            &env,
            "d = C_DurationUtil.CreateDuration(); d:SetTimeFromStart(secretwrap(20), 30, 1)",
        );
        assert_slot_values(&env, "d", [20.0, 30.0, 1.0], true);
    }

    #[test]
    fn duration_secret_timing_protects_each_slot_through_lifecycle() {
        let env = WowLuaEnv::new().unwrap();
        run(
            &env,
            "d = C_DurationUtil.CreateDuration(); d:SetClock(C_DurationUtil.CreateManualClock(25))",
        );
        run(&env, "d:SetTimeFromEnd(secretwrap(50, 30, nil))");
        run(
            &env,
            "copy = d:Copy(); assigned = C_DurationUtil.CreateDuration(); assigned:Assign(d)",
        );
        assert_slot_values(&env, "d", [50.0, 30.0, 1.0], true);
        assert_slot_values(&env, "copy", [50.0, 30.0, 1.0], true);
        assert_slot_values(&env, "assigned", [50.0, 30.0, 1.0], true);
        run(&env, "d:SetTimeFromStart(10, 20, 2)");
        assert_slot_values(&env, "d", [10.0, 20.0, 2.0], true);
        run(&env, "d:SetTimeSpan(secretwrap(12), 18)");
        assert_slot_values(&env, "d", [12.0, 6.0, 1.0], true);
        run(&env, "d:Reset()");
        assert_slot_values(&env, "d", [0.0, 0.0, 1.0], true);
        run(
            &env,
            "plain = C_DurationUtil.CreateDuration(); plain:SetTimeFromStart(3, 4); d:Assign(plain)",
        );
        assert_slot_values(&env, "d", [3.0, 4.0, 1.0], true);
        run(&env, "d:SetToDefaults()");
        assert_slot_values(&env, "d", [0.0, 0.0, 1.0], false);
        assert_slot_values(&env, "copy", [50.0, 30.0, 1.0], true);
        assert_slot_values(&env, "assigned", [50.0, 30.0, 1.0], true);
    }

    #[test]
    fn duration_secret_invalid_arguments_leave_each_slot_unchanged() {
        let env = WowLuaEnv::new().unwrap();
        run(
            &env,
            "d = C_DurationUtil.CreateDuration(); d:SetTimeFromStart(secretwrap(20, 30, 2))",
        );
        let invalid = [
            "d:SetTimeFromStart(newproxy(true), 2)",
            "d:SetTimeFromEnd(secretwrap(40, -1, 1))",
            "d:SetTimeFromStart(secretwrap(10, 20, -1))",
            "d:SetTimeFromStart(secretwrap(10, 20, math.huge))",
            "d:SetTimeFromEnd(secretwrap(0 / 0, 2, 1))",
            "d:SetTimeSpan(secretwrap(5, 4))",
            "d:SetTimeFromStart(10, 20, newproxy(true))",
        ];
        for expression in invalid {
            run(
                &env,
                &format!("assert(not pcall(function() {expression} end))"),
            );
            assert_slot_values(&env, "d", [20.0, 30.0, 2.0], true);
        }
        run(
            &env,
            "assert(d:GetStartTime() == 20 and d:GetTotalDuration() == 30 and d:GetModRate() == 2)",
        );
    }

    const TAINTED_REJECTIONS: &str = r#"
        plain = C_DurationUtil.CreateDuration()
        plain:SetTimeFromStart(2, 3)
        local wrapped = secretwrap(12)
        local function tainted()
            assert(not issecure())
            for _, mutate in ipairs({
                function() d:SetTimeFromStart(1, 2) end,
                function() d:SetTimeFromEnd(9, 2) end,
                function() d:SetTimeSpan(1, 2) end,
                function() plain:SetTimeFromStart(wrapped, 2) end,
                function() plain:Assign(d) end,
                function() d:Assign(plain) end,
                function() d:Reset() end,
                function() d:SetToDefaults() end,
                function() d:SetClock({time=30}) end,
            }) do
                assert(not pcall(mutate))
            end
            assert(not plain:HasSecretValues() and plain:GetStartTime() == 2)
        end
        debug.setobjecttaint(tainted, 'DurationCoreProbe')
        tainted()
    "#;

    #[test]
    fn duration_secret_tainted_rejections_leave_each_slot_unchanged() {
        let env = WowLuaEnv::new().unwrap();
        run(
            &env,
            "d = C_DurationUtil.CreateDuration(); d:SetTimeFromStart(secretwrap(20, 30, 2))",
        );
        run(&env, TAINTED_REJECTIONS);
        assert_slot_values(&env, "d", [20.0, 30.0, 2.0], true);
        assert_slot_values(&env, "plain", [2.0, 3.0, 1.0], false);
        run(
            &env,
            "assert(d:GetStartTime() == 20 and d:GetTotalDuration() == 30)",
        );
    }
}

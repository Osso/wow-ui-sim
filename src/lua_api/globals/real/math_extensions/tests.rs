use crate::lua_api::WowLuaEnv;

fn assert_lua(code: &str) {
    WowLuaEnv::new().unwrap().exec(code).unwrap();
}

#[test]
fn math_extensions_validate_strict_number_arguments() {
    assert_lua(
        r#"
        local cases = {
            { math.clamp, 2, "clampedValue = math.clamp", {9, 0, 4}, 4, {-5, 0, 4}, 0 },
            { math.isfinite, 1, "finite = math.isfinite", {-5}, true, {math.huge}, false },
            { math.isinf, 1, "infinite = math.isinf", {7}, false, {math.huge}, true },
            { math.isnan, 1, "nan = math.isnan", {math.huge - math.huge}, true, {7}, false },
            { math.lerp, 3, "interpolatedValue = math.lerp", {2, 6, 0.25}, 3, {2, 6, 0.5}, 4 },
            { math.normalize, 2, "normalizedValue = math.normalize", {2, 1, 5}, 0.25, {3, 1, 5}, 0.5 },
            { math.remap, 5, "remappedValue = math.remap", {2, 1, 5, 10, 30}, 15, {3, 1, 5, 10, 30}, 20 },
            { math.saturate, 1, "saturatedValue = math.saturate", {0.25}, 0.25, {2}, 1 },
        }
        for _, case in ipairs(cases) do
            local f, index, usage, args, want, other, otherWant = unpack(case)
            assert(f(unpack(args)) == want and f(unpack(other)) == otherWant, usage)
            local ok, err = pcall(f, unpack(args, 1, index - 1))
            assert(not ok and err:find("bad argument #" .. index, 1, true), tostring(err))
            assert(err:find("Usage: local " .. usage, 1, true), err)
            args[index] = "2"
            ok, err = pcall(f, unpack(args))
            assert(not ok and err:find("Usage: local " .. usage, 1, true), tostring(err))
        end
    "#,
    );
}

#[test]
fn math_extensions_validate_and_use_round_precision() {
    assert_lua(
        r#"
        assert(math.round(124, "-1") == 120)
        assert(math.round(2.25, 1) == 2.3)
        assert(math.round(1.5, nil) == 2)
        local ok, err = pcall(math.round, "2.25", 1)
        assert(not ok and err:find("bad argument #1", 1, true), tostring(err))
        for _, precision in ipairs({ {}, math.huge, -math.huge, math.huge - math.huge, 2^31 }) do
            ok, err = pcall(math.round, 2.25, precision)
            assert(not ok and err:find("outside of expected range -2147483648 to 2147483647", 1, true), tostring(err))
            assert(err:find("Usage: local roundedValue = math.round", 1, true), err)
        end
    "#,
    );
}

#[test]
fn math_extensions_validate_and_use_sign_and_wrap_arguments() {
    assert_lua(
        r#"
        assert(math.sign("-4") == -1 and math.sign("2") == 1)
        assert(math.wrap("-1", "0", "5") == 4)
        assert(math.wrap("7", "0", "5") == 2)
        local ok, err = pcall(math.sign, {})
        assert(not ok and err:find("must be a finite number - Usage: local sign = math.sign", 1, true), tostring(err))
        ok, err = pcall(math.wrap, 7, 0, {})
        assert(not ok and err:find("bad argument #3", 1, true), tostring(err))
        assert(err:find("must be a finite number - Usage: local wrapped = math.wrap", 1, true), err)
    "#,
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn math_extensions_forever_requires_finite_sign_and_wrap_arguments() {
    assert_lua(
        r#"
        assert(math.sign(-4) == -1 and math.sign(4) == 1)
        assert(math.wrap(-1, 0, 5) == 4 and math.wrap(7, 0, 5) == 2)
        for _, nonfinite in ipairs({ math.huge, -math.huge, math.huge - math.huge }) do
            local ok, err = pcall(math.sign, nonfinite)
            assert(not ok and err:find("must be a finite number", 1, true), tostring(err))
            for index = 1, 3 do
                local args = { 2, 0, 4 }
                args[index] = nonfinite
                ok, err = pcall(math.wrap, unpack(args))
                assert(not ok and err:find("bad argument #" .. index, 1, true), tostring(err))
                assert(err:find("must be a finite number", 1, true), err)
            end
        end
    "#,
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn math_extensions_retail_sign_accepts_infinity() {
    assert_lua(
        r#"
        assert(math.sign(-math.huge) == -1 and math.sign(math.huge) == 1)
        assert(math.sign(-3) == -1 and math.sign(3) == 1)
    "#,
    );
}

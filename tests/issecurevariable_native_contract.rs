#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

// Clean-room 2026-12-20 item 12, native Retail and Forever usage error.
#[test]
fn issecurevariable_rejects_invalid_arguments_with_native_usage() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local usage = 'Usage: issecurevariable([table,] "variable")'
            local function check(...)
                local ok, err = pcall(issecurevariable, ...)
                assert(not ok and err == usage, tostring(err))
            end
            check(nil, 'name')
            check(nil)
            check({}, nil)
            check()
            "#,
        )
        .unwrap();
}

// Clean-room 2026-12-20 item 12, native Retail and Forever two-result shape.
#[test]
fn issecurevariable_returns_bool_and_explicit_source() {
    WowLuaEnv::new().unwrap().exec(RESULTS).unwrap();
}

const RESULTS: &str = r#"
    local vars = { clean = 7 }
    local function writeTainted() vars[1] = 42 end
    debug.setobjecttaint(writeTainted, 'VariableSource')
    writeTainted()

    local function expect(secure, source, ...)
        assert(select('#', ...) == 2)
        local actual, observedSource = ...
        assert(actual == secure and observedSource == source, tostring(observedSource))
    end

    expect(true, nil, issecurevariable('print'))
    expect(true, nil, issecurevariable('LaneIMissingGlobal'))
    expect(true, nil, issecurevariable(vars, 'clean'))
    expect(true, nil, issecurevariable(vars, 'missing'))
    expect(false, 'VariableSource', issecurevariable(vars, 1))
"#;

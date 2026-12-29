//! `xpcall` as the client has it (clean-room answer 408).

use wow_ui_sim::lua_api::WowLuaEnv;

fn check(code: &str) {
    WowLuaEnv::new()
        .expect("Lua environment")
        .exec(code)
        .expect("xpcall should match the client");
}

#[test]
fn arguments_and_results_pass_with_their_nil_values() {
    check(
        r##"
        local function count(...) return select("#", ...), ... end
        local handler = function() error("no error expected") end
        assert(select("#", xpcall(count, handler, nil, 2, nil)) == 5)
        local ok, total, first, second, third = xpcall(count, handler, nil, 2, nil)
        assert(ok == true and total == 3 and first == nil and second == 2 and third == nil)
        assert(select("#", xpcall(function() end, handler)) == 1)
        "##,
    );
}

#[test]
fn the_handler_gets_the_error_value_and_sees_the_failing_function() {
    check(
        r#"
        local thrown, seen, stack = {}
        local function failing_step() error(thrown) end
        local results = { xpcall(failing_step, function(value)
            seen, stack = value, debugstack()
            return "handled", "second"
        end) }
        assert(seen == thrown, "the error value is passed unchanged")
        -- Lua 5.1 has no name for a function that native code calls: the entry has its line.
        assert(stack:find("in function <(string):3>", 1, true), stack)
        assert(#results == 2 and results[1] == false and results[2] == "handled")
        "#,
    );
}

/// `RunScript` raises the error value of its chunk again. The bytes of a string need not be UTF-8.
#[test]
fn an_error_value_of_each_type_passes_unchanged() {
    check(
        r#"
        local function same(value) return value end
        local text = setmetatable({}, { __tostring = function() return "converted" end })
        local values = { text, nil, true, 0.1, "byte \255" }
        for index = 1, 5 do
            Thrown = values[index]
            local function raise() error(Thrown, 0) end
            local direct = "error(Thrown, 0)"
            local nested = "RunScript('error(Thrown, 0)')"
            local results = {
                { pcall(raise) }, { xpcall(raise, same) },
                { pcall(RunScript, direct) }, { xpcall(RunScript, same, direct) },
                { pcall(RunScript, nested) }, { xpcall(RunScript, same, nested) },
            }
            for path, result in ipairs(results) do
                assert(result[1] == false, index .. "/" .. path)
                assert(rawequal(result[2], Thrown),
                    index .. "/" .. path .. ": " .. tostring(result[2]))
            end
        end
        "#,
    );
}

#[test]
fn the_handler_gets_its_own_error() {
    check(
        r#"
        local calls = {}
        local ok, value = xpcall(function() error("first", 0) end, function(message)
            calls[#calls + 1] = message
            if #calls == 1 then error("second", 0) end
            return "handled " .. message
        end)
        assert(#calls == 2 and calls[1] == "first" and calls[2] == "second")
        assert(ok == false and value == "handled second", value)
        "#,
    );
}

#[test]
fn a_handler_that_always_fails_ends_at_the_call_depth_limit() {
    check(
        r#"
        local calls = 0
        local ok, value = xpcall(error, function()
            calls = calls + 1
            error("again")
        end)
        assert(ok == false and value == "error in error handling", value)
        assert(calls > 100 and calls < 225, calls)
        local nextOk, nextValue = xpcall(function() return "works" end, print)
        assert(nextOk and nextValue == "works", "the call depth is restored")
        "#,
    );
}

#[test]
fn a_handler_that_is_no_function_gives_an_error_only_when_it_is_needed() {
    check(
        r#"
        local ok, value = xpcall(function() return 7 end, nil)
        assert(ok and value == 7)
        ok, value = xpcall(error, nil, "failed")
        assert(ok == false and value == "error in error handling", value)
        ok, value = pcall(xpcall, error)
        assert(not ok and value:find("bad argument #2 to 'xpcall' (value expected)", 1, true), value)
        "#,
    );
}

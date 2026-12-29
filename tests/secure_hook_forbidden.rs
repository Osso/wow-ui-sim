//! `docs/specs/secure-hook-forbidden.md`: answer 375 b1-b8.

use wow_ui_sim::lua_api::WowLuaEnv;

fn run(script: &str) {
    let env = WowLuaEnv::new().expect("create the Lua environment");
    env.exec(script).expect("the script holds");
}

#[test]
fn hooksecurefunc_raises_for_bad_arguments_and_for_a_value_that_is_no_function() {
    run(r#"
        local function has(text, ...)
            local ok, message = pcall(hooksecurefunc, ...)
            assert(ok == false and message:find(text, 1, true), tostring(message))
        end
        local usage = 'Usage: hooksecurefunc([table,] "function", hookfunc)'
        local hook = function() end
        has(usage)
        has(usage, 'HookNameWithoutHook')
        has(usage, {}, 'name')
        has(usage, {}, {}, hook)
        has('hooksecurefunc(): HookAbsentName is not a function', 'HookAbsentName', hook)
        has('hooksecurefunc(): member is not a function', { member = 1 }, 'member', hook)
    "#);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_marked_function_refuses_a_hook_in_both_forms() {
    run(r#"
        local calls = 0
        local hook = function() calls = calls + 1 end
        function HookForbiddenGlobal() end
        local object = { Method = HookForbiddenGlobal }
        assert(select('#', setsecurehookforbidden(HookForbiddenGlobal)) == 0)
        local function refused(text, ...)
            local ok, message = pcall(hooksecurefunc, ...)
            assert(ok == false and message:find(text, 1, true), tostring(message))
        end
        local function both()
            refused('hooksecurefunc(): HookForbiddenGlobal is forbidden for hooking', 'HookForbiddenGlobal', hook)
            refused('hooksecurefunc(): Method is forbidden for hooking', object, 'Method', hook)
        end
        both()
        debug.setobjecttaint(both, 'HookForbiddenAddon')
        both()
        HookForbiddenGlobal()
        assert(calls == 0)
        HookForbiddenGlobal = function() end
        hooksecurefunc('HookForbiddenGlobal', hook)
        HookForbiddenGlobal()
        assert(calls == 1, 'the mark belongs to the function, not to the name')
    "#);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_hook_that_exists_stays() {
    run(r#"
        local calls = 0
        local object = { Method = function() end }
        hooksecurefunc(object, 'Method', function() calls = calls + 1 end)
        setsecurehookforbidden(object.Method)
        object.Method()
        assert(calls == 1)
        assert(not pcall(hooksecurefunc, object, 'Method', function() end))
    "#);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn setsecurehookforbidden_checks_the_type_before_the_taint() {
    // The read of a tainted `seen` field taints the reader, so the secure call is first.
    run(r#"
        setsecurehookforbidden(math.abs)
        assert(not pcall(hooksecurefunc, math, 'abs', function() end))
        local seen = {}
        local function caller()
            seen.name = select(2, pcall(setsecurehookforbidden, 'print'))
            seen.taint = select(2, pcall(setsecurehookforbidden, function() end))
        end
        debug.setobjecttaint(caller, 'HookForbiddenAddon')
        caller()
        assert(seen.name:find('Usage: setsecurehookforbidden(function)', 1, true), seen.name)
        assert(seen.taint:find('setsecurehookforbidden(): cannot call from a tainted context', 1, true), seen.taint)
    "#);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_mark_does_not_keep_its_function_alive() {
    run(r#"
        local alive = setmetatable({}, { __mode = 'v' })
        local function mark()
            local captured = {}
            local target = function() return captured end
            alive[1] = target
            setsecurehookforbidden(target)
        end
        mark()
        collectgarbage('collect')
        collectgarbage('collect')
        assert(alive[1] == nil)
    "#);
}

//! `docs/specs/pcallwithenv.md`: answer 375 a1-a8.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn run(script: &str) {
    let env = WowLuaEnv::new().expect("create the Lua environment");
    env.exec(script).expect("the script holds");
}

#[test]
fn a_success_gives_true_and_all_results_and_restores_the_environment() {
    run(r#"
        local function read(...) return value, select('#', ...), ... end
        local before = getfenv(read)
        local function pack(...) return { n = select('#', ...), ... } end
        local got = pack(pcallwithenv(read, { value = 7, select = select }, 'a', nil, nil))
        assert(got.n == 6, got.n)
        assert(got[1] == true and got[2] == 7 and got[3] == 3 and got[4] == 'a')
        assert(getfenv(read) == before)
    "#);
}

#[test]
fn an_error_gives_false_and_the_value_and_restores_the_environment() {
    run(r#"
        local reason = {}
        local function fail() raise(reason) end
        local before = getfenv(fail)
        local handled = 0
        local saved = geterrorhandler()
        seterrorhandler(function() handled = handled + 1 end)
        local count = select('#', pcallwithenv(fail, { raise = error }))
        local ok, value = pcallwithenv(fail, { raise = error })
        seterrorhandler(saved)
        assert(count == 2 and ok == false and value == reason)
        assert(handled == 0, 'pcallwithenv called the error handler')
        assert(getfenv(fail) == before)
    "#);
}

#[test]
fn the_environment_belongs_to_the_function_object_during_the_call() {
    run(r#"
        local other = function() return value end
        local function outer(deep)
            if deep then return value, other() end
            return self(true)
        end
        setfenv(other, { value = 'own' })
        local ok, again, separate = pcallwithenv(outer, { value = 'new', self = outer })
        assert(ok and again == 'new' and separate == 'own')
    "#);
}

#[test]
fn the_old_environment_survives_a_collection_during_the_call() {
    run(r#"
        local function read() if collect then collect('collect') end return value end
        setfenv(read, { value = 'old' })
        local ok, value = pcallwithenv(read, { value = 'new', collect = collectgarbage })
        assert(ok and value == 'new')
        assert(read() == 'old')
    "#);
}

#[test]
fn a_native_function_ignores_the_environment() {
    run(r#"
        local ok, value = pcallwithenv(math.abs, {}, -3)
        assert(ok and value == 3)
    "#);
}

#[test]
fn bad_arguments_and_a_protected_environment_raise() {
    run(r#"
        local function has(text, ...)
            local ok, message = pcall(pcallwithenv, ...)
            assert(ok == false and message:find(text, 1, true), tostring(message))
        end
        local usage = 'Usage: local success, ... = pcallwithenv(f, env, [args...])'
        has(usage)
        has(usage, 'print', {})
        has(usage, function() end)
        has(usage, function() end, 1)
        local guarded = setmetatable({}, { __environment = false })
        local called = false
        local mark = function() called = true end
        local function target() mark() end
        setfenv(target, guarded)
        has('cannot use pcallwithenv on a function with a protected environment', target, {})
        assert(not called)
        assert(pcallwithenv(function() return 1 end, guarded))
    "#);
}

#[test]
fn a_tainted_caller_can_use_it() {
    run(r#"
        local ok, secure
        local function caller()
            ok, secure = pcallwithenv(function() return check() end, { check = issecure })
        end
        debug.setobjecttaint(caller, 'PcallWithEnvAddon')
        caller()
        assert(ok == true and secure == false)
    "#);
}

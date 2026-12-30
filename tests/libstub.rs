//! LibStub, the library loader of most addons, runs unchanged. The fixture is the
//! public domain file of <https://repos.wowace.com/wow/libstub/trunk/LibStub.lua>.

use wow_ui_sim::lua_api::WowLuaEnv;

const LIBSTUB: &str = include_str!("fixtures/libstub/LibStub.lua");
const CALLBACK_LIBRARY: &str = include_str!("fixtures/libstub/CallbackLibrary.lua");

fn env_with_libstub() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    // The Classic clients get this alias from the stock Lua files, which this environment has not.
    env.exec("strmatch = string.match").unwrap();
    env.exec(LIBSTUB).expect("LibStub loads");
    env
}

#[test]
fn libstub_registers_and_returns_a_library() {
    env_with_libstub()
        .exec(
            r#"
            local lib, old = LibStub:NewLibrary("TestLib", "r3")
            assert(type(lib) == "table" and old == nil)
            local found, minor = LibStub:GetLibrary("TestLib")
            assert(found == lib and minor == 3, minor)
            assert(LibStub("TestLib") == lib, "call form")
            "#,
        )
        .unwrap();
}

#[test]
fn libstub_upgrades_only_to_a_newer_version() {
    env_with_libstub()
        .exec(
            r#"
            local lib = LibStub:NewLibrary("TestLib", 2)
            assert(LibStub:NewLibrary("TestLib", 2) == nil, "same version")
            assert(LibStub:NewLibrary("TestLib", 1) == nil, "older version")
            local newer, old = LibStub:NewLibrary("TestLib", 3)
            assert(newer == lib and old == 2, old)
            "#,
        )
        .unwrap();
}

#[test]
fn libstub_raises_an_error_for_an_unknown_library_unless_silent() {
    env_with_libstub()
        .exec(
            r#"
            assert(LibStub("Missing", true) == nil)
            local ok, message = pcall(LibStub.GetLibrary, LibStub, "Missing")
            assert(not ok and message:find("Cannot find a library instance", 1, true), message)
            "#,
        )
        .unwrap();
}

fn env_with_callback_library() -> WowLuaEnv {
    let env = env_with_libstub();
    env.exec(CALLBACK_LIBRARY)
        .expect("the callback library loads");
    env
}

#[test]
fn test_callbackhandler_loads() {
    env_with_callback_library()
        .exec(
            r#"
            local lib, minor = LibStub:GetLibrary("CallbackHandler-1.0")
            assert(type(lib.New) == "function" and minor == 1, minor)
            "#,
        )
        .unwrap();
}

#[test]
fn test_callbackhandler_works() {
    env_with_callback_library()
        .exec(
            r#"
            local object, listener, calls = {}, {}, {}
            object.callbacks = LibStub("CallbackHandler-1.0"):New(object)
            object:RegisterCallback("OnTest", function(event, value)
                table.insert(calls, event .. value)
            end)
            function listener:OnMethod(event, value) self.got = event .. value end
            object.RegisterCallback(listener, "OnTest", "OnMethod")

            object.callbacks:Fire("OnTest", 1)
            assert(table.concat(calls, ",") == "OnTest1" and listener.got == "OnTest1")
            object:UnregisterCallback("OnTest")
            object.callbacks:Fire("OnTest", 2)
            assert(#calls == 1 and listener.got == "OnTest2")
            "#,
        )
        .unwrap();
}

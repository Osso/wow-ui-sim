//! LibStub, the library loader of most addons, runs unchanged. The fixture is the
//! public domain file of <https://repos.wowace.com/wow/libstub/trunk/LibStub.lua>.

use wow_ui_sim::lua_api::WowLuaEnv;

const LIBSTUB: &str = include_str!("fixtures/libstub/LibStub.lua");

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

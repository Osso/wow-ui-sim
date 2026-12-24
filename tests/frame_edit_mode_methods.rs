#[cfg(target_os = "linux")]
extern crate wow_ui_sim_dylib;

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("create Lua env")
}

#[test]
fn unit_level_non_attackable_color_is_available() {
    let env = env();
    crate::common::load_color_globals(&env);
    let result: (f64, f64, f64) = env
        .eval("return UNIT_LEVEL_NON_ATTACKABLE.r, UNIT_LEVEL_NON_ATTACKABLE.g, UNIT_LEVEL_NON_ATTACKABLE.b")
        .expect("read unit-level color");

    // GlobalColor row 00ffd100. Wrath has no such constant and keeps the startup value.
    let green = if cfg!(feature = "client-wrath") {
        1.0
    } else {
        209.0 / 255.0
    };
    assert_eq!((result.0, result.2), (1.0, 0.0));
    assert!((result.1 - green).abs() < 1e-6, "{result:?}");
}

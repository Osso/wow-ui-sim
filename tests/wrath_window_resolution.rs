//! The resolution list of the stock 3.3.5 video options holds the size of the window.
#![cfg(feature = "client-wrath")]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn the_resolution_is_the_size_of_the_window() {
    let env = WowLuaEnv::new().expect("Lua environment");
    for (width, height) in [(1600.0, 1200.0), (1920.0, 1080.0)] {
        env.set_screen_size(width, height);
        let shown: String = env
            .eval("return (({GetScreenResolutions()})[GetCurrentResolution()])")
            .expect("one resolution");
        assert_eq!(shown, format!("{width}x{height}"));
    }
}

//! Colour constants of the Classic clients come from the client's own GlobalColor rows,
//! and a name without a row is nil.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(not(feature = "client-wrath"))]
fn assert_catalog(env: &WowLuaEnv, vendor_loaded: bool) {
    let expected = if cfg!(feature = "client-mists") {
        "local EXPECTED_COUNT, EXPECTED_GLYPH = 214, 'ff66bbff'"
    } else {
        "local EXPECTED_COUNT, EXPECTED_GLYPH = 201, nil"
    };
    env.exec(&format!(
        "{expected}\nlocal VENDOR_LOADED = {vendor_loaded}\n{}",
        include_str!("classic_global_colors/catalog.lua")
    ))
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn colour_constants_do_not_exist_before_color_lua() {
    let env = WowLuaEnv::new().unwrap();
    assert_catalog(&env, false);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn vendor_color_file_publishes_the_client_rows() {
    use crate::common::blizzard_addon_harness::with_blizzard_addon_closure;
    with_blizzard_addon_closure(&["Blizzard_SharedXMLBase"], &[], |env, _| {
        assert_catalog(env, true);
    });
}

#[cfg(feature = "client-wrath")]
#[test]
fn wrath_has_no_color_namespace() {
    let env = WowLuaEnv::new().unwrap();
    assert!(env.eval::<bool>("C_UIColor == nil").unwrap());
}

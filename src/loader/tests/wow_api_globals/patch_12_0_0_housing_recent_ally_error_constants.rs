//! Focused retail 12.0.0 housing and recent-ally error constant tests.

#![cfg(feature = "retail-12-0-0")]

use super::super::*;

#[test]
fn test_patch_12_0_0_housing_recent_ally_error_constants() {
    // PTR 12.1.7 has 11 more errors before these names.
    let ptr_offset = if cfg!(feature = "client-ptr") { 11 } else { 0 };
    let env = WowLuaEnv::new().unwrap();
    for (name, retail) in [
        ("LE_GAME_ERR_HOUSING_RESULT_MISSING_EXPANSION_ACCESS", 1223),
        ("LE_GAME_ERR_HOUSING_RESULT_PERMISSION_DENIED", 1224),
        ("LE_GAME_ERR_RECENT_ALLY_PIN_SERVER_ERROR", 1239),
    ] {
        let value: i32 = env.eval(&format!("return {name}")).unwrap();
        assert_eq!(value, retail + ptr_offset, "{name}");
    }
}

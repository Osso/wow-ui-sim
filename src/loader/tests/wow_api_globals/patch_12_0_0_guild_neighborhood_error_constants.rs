//! Focused retail 12.0.0 guild-neighborhood error constant tests.

#![cfg(feature = "retail-12-0-0")]

use super::super::*;

#[test]
fn test_patch_12_0_0_guild_neighborhood_error_constants() {
    // PTR 12.1.7 has 11 more errors before these names.
    let ptr_offset = if cfg!(feature = "client-ptr") { 11 } else { 0 };
    let env = WowLuaEnv::new().unwrap();
    for (name, retail) in [
        ("LE_GAME_ERR_GUILD_NEIGHBORHOOD_BUILT_HOUSE_S", 1226),
        ("LE_GAME_ERR_GUILD_NEIGHBORHOOD_NEW_SUBDIVISION", 1228),
        ("LE_GAME_ERR_GUILD_NEIGHBORHOOD_SOLD_HOUSE_S", 1227),
    ] {
        let value: i32 = env.eval(&format!("return {name}")).unwrap();
        assert_eq!(value, retail + ptr_offset, "{name}");
    }
}

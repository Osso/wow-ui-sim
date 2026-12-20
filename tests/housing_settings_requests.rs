#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::c_api::c_housing::house_settings::HouseSettingsRequest;
use wow_ui_sim::lua_api::WowLuaEnv;

// Clean-room 2026-12-20 item 16: a save requests settings without changing the cache.
#[test]
fn house_settings_save_requests_keep_the_cold_access_mask() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local player = UnitGUID('player')
        assert(select('#', C_Housing.GetHousingAccessFlags()) == 1)
        assert(C_Housing.GetHousingAccessFlags() == 0)
        C_Housing.SaveHouseSettings(player, 1)
        assert(C_Housing.GetHousingAccessFlags() == 0)
        "#,
    )
    .unwrap();
    let player: String = env.eval("return UnitGUID('player')").unwrap();
    assert_eq!(
        env.state().borrow().housing.settings.outbound_requests,
        [HouseSettingsRequest {
            cosmetic_owner_guid: player,
            access_flags: 1
        }]
    );
}

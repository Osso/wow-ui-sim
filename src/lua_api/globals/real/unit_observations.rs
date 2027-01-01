#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    classic_client_api
))]
pub(crate) use sim_combat::lua_api::globals::real::unit_observations::register_admin;
#[cfg(any(classic_client_api, modern_retail_api))]
pub(crate) use sim_combat::lua_api::globals::real::unit_observations::register_all;
#[cfg(all(test, modern_retail_api))]
#[test]
fn unit_observations_distinguish_unit_tokens_and_clear() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetUnitObservations('{"units":{"player":{"trivial":false,"powerBarTimers":1,"alliedRace":true,"heritageArmorUnlocked":false},"target":{"trivial":true,"powerBarTimers":3,"alliedRace":true,"heritageArmorUnlocked":true}}}')
        assert(not UnitIsTrivial('player') and UnitIsTrivial('target'))
        assert(UnitNumPowerBarTimers('player') == 1 and UnitNumPowerBarTimers('target') == 3)
        local allied,heritage = UnitAlliedRaceInfo('player')
        assert(allied and not heritage)
        allied,heritage = UnitAlliedRaceInfo('target')
        assert(allied and heritage)
        A_Admin.SetUnitObservations('{}')
        assert(not UnitIsTrivial('target') and UnitNumPowerBarTimers('target') == 0)
        allied,heritage = UnitAlliedRaceInfo('target')
        assert(not allied and not heritage)
    "#).unwrap();
}

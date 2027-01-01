pub(crate) use sim_system::lua_api::globals::real::global_observations::register_admin;
pub(crate) use sim_system::lua_api::globals::real::global_observations::register_all;
#[cfg(all(test, modern_retail_api))]
const HOST_VALUES_1: &str = r#"
        A_Admin.SetGlobalObservations('{"dualWieldAllowed":true,"dualWieldPenalty":false,"ignoreDualWieldWeapon":true,"showResetInstances":true,"consoleActive":false,"jailersTowerLevel":7,"nativeRealmId":501}')
        assert(CanDualWield() == true)
        assert(HasDualWieldPenalty() == false)
        assert(HasIgnoreDualWieldWeapon() == true)
        assert(CanShowResetInstances() == true)
        assert(ConsoleIsActive() == false)
        assert(GetJailersTowerLevel() == 7)
        assert(GetNativeRealmID() == 501)
        A_Admin.SetGlobalObservations('{"dualWieldAllowed":false,"dualWieldPenalty":true,"ignoreDualWieldWeapon":false,"showResetInstances":false,"consoleActive":true,"jailersTowerLevel":12,"nativeRealmId":672}')
        assert(CanDualWield() == false)
        assert(HasDualWieldPenalty() == true)
        assert(HasIgnoreDualWieldWeapon() == false)
        assert(CanShowResetInstances() == false)
        assert(ConsoleIsActive() == true)
        assert(GetJailersTowerLevel() == 12)
        assert(GetNativeRealmID() == 672)
        A_Admin.SetGlobalObservations('{}')
        assert(CanDualWield() == false)
        assert(HasDualWieldPenalty() == false)
        assert(HasIgnoreDualWieldWeapon() == false)
        assert(CanShowResetInstances() == false)
        assert(ConsoleIsActive() == false)
        assert(GetJailersTowerLevel() == 0)
        assert(GetNativeRealmID() == 0)
    "#;

#[cfg(all(test, modern_retail_api))]
#[test]
fn global_observations_1_replace_host_values() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(HOST_VALUES_1)
        .unwrap();
}

#[cfg(all(test, modern_retail_api))]
const HOST_VALUES_2: &str = r#"
        A_Admin.SetGlobalObservations('{"osLocale":"frFR","parentalKickSeconds":180.0,"taxiBenchmarkMode":true,"collisionEnabled":false,"tournamentRealm":true,"specialSplashScreen":false,"splashFrameAllowed":true}')
        assert(GetOSLocale() == "frFR")
        assert(GetSecondsUntilParentalControlsKick() == 180.0)
        assert(GetTaxiBenchmarkMode() == true)
        assert(IsCollisionEnabled() == false)
        assert(IsOnTournamentRealm() == true)
        assert(ShouldShowSpecialSplashScreen() == false)
        assert(SplashFrameCanBeShown() == true)
        A_Admin.SetGlobalObservations('{"osLocale":"enUS","parentalKickSeconds":60.0,"taxiBenchmarkMode":false,"collisionEnabled":true,"tournamentRealm":false,"specialSplashScreen":true,"splashFrameAllowed":false}')
        assert(GetOSLocale() == "enUS")
        assert(GetSecondsUntilParentalControlsKick() == 60.0)
        assert(GetTaxiBenchmarkMode() == false)
        assert(IsCollisionEnabled() == true)
        assert(IsOnTournamentRealm() == false)
        assert(ShouldShowSpecialSplashScreen() == true)
        assert(SplashFrameCanBeShown() == false)
        A_Admin.SetGlobalObservations('{}')
        assert(GetOSLocale() == "")
        assert(GetSecondsUntilParentalControlsKick() == nil)
        assert(GetTaxiBenchmarkMode() == false)
        assert(IsCollisionEnabled() == false)
        assert(IsOnTournamentRealm() == false)
        assert(ShouldShowSpecialSplashScreen() == false)
        assert(SplashFrameCanBeShown() == false)
    "#;

#[cfg(all(test, modern_retail_api))]
#[test]
fn global_observations_2_replace_host_values() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(HOST_VALUES_2)
        .unwrap();
}

#[cfg(all(test, not(feature = "client-wrath")))]
#[test]
fn map_difficulty_observations_distinguish_map_and_current_selector() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetGlobalObservations('{"mapsWithDifficultyChange":[10],"currentMapDifficultyChangeAllowed":false}')
        assert(CanMapChangeDifficulty(10) and not CanMapChangeDifficulty(20))
        assert(not CanMapChangeDifficulty())
        A_Admin.SetGlobalObservations('{"mapsWithDifficultyChange":[20],"currentMapDifficultyChangeAllowed":true}')
        assert(not CanMapChangeDifficulty(10) and CanMapChangeDifficulty(20))
        assert(CanMapChangeDifficulty(nil))
    "#).unwrap();
}

#[cfg(all(test, not(feature = "client-wrath")))]
#[test]
fn cpu_bound_observation_preserves_unknown() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        A_Admin.SetGlobalObservations('{"cpuBound":true}')
        assert(IsCpuBound() == true)
        A_Admin.SetGlobalObservations('{"cpuBound":false}')
        assert(IsCpuBound() == false)
        A_Admin.SetGlobalObservations('{}')
        assert(select('#', IsCpuBound()) == 1 and IsCpuBound() == nil)
    "#,
        )
        .unwrap();
}

#[cfg(all(test, modern_retail_api))]
#[test]
fn pvp_gear_stat_rule_reads_supplied_result() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        A_Admin.SetGlobalObservations('{"pvpGearStatRules":true}')
        assert(GetPVPGearStatRules() == true)
        A_Admin.SetGlobalObservations('{"pvpGearStatRules":false}')
        assert(GetPVPGearStatRules() == false)
    "#,
        )
        .unwrap();
}

#[cfg(all(test, modern_retail_api))]
#[test]
fn islands_weekly_poi_reads_supplied_result() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        A_Admin.SetGlobalObservations('{"showIslandsWeeklyPoi":true}')
        assert(ShouldShowIslandsWeeklyPOI() == true)
        A_Admin.SetGlobalObservations('{"showIslandsWeeklyPoi":false}')
        assert(ShouldShowIslandsWeeklyPOI() == false)
    "#,
        )
        .unwrap();
}

#[cfg(all(test, not(feature = "client-wrath")))]
#[test]
fn player_difficulty_permission_preserves_independent_flags() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetGlobalObservations('{"playerDifficultyChange":[true,false],"currentMapDifficultyChangeAllowed":false}')
        local allowed, ready = CanChangePlayerDifficulty()
        assert(allowed == true and ready == false)
        assert(not CanMapChangeDifficulty())
        A_Admin.SetGlobalObservations('{"playerDifficultyChange":[false,true],"currentMapDifficultyChangeAllowed":true}')
        local allowed, ready = CanChangePlayerDifficulty()
        assert(allowed == false and ready == true)
        assert(CanMapChangeDifficulty())
        A_Admin.SetGlobalObservations('{}')
        assert(select('#', CanChangePlayerDifficulty()) == 0)
    "#).unwrap();
}

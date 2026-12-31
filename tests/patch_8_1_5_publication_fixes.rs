//! Unused historical members stay absent on Retail; the Classic clients keep the one that they document.
#[cfg(feature = "client-retail")]
pub(crate) const REMOVED_MEMBERS: &[&str] = &[
    "C_AreaPoiInfo.GetAreaPOITimeLeft",
    "C_Calendar.GetDate",
    "C_ChatInfo.ReportPlayer",
    "C_Club.AddClubStreamToChatWindow",
    "C_DateAndTime.GetDateFromEpoch",
    "C_DateAndTime.GetTodaysDate",
    "C_DateAndTime.GetYesterdaysDate",
    "C_PvP.GetBrawlInfo",
    "C_ReportSystem.ReportPlayer",
    "C_Social.GetLastScreenshot",
    "C_Social.GetNumCharactersPerMedia",
    "C_Social.GetScreenshotByIndex",
];

#[cfg(feature = "client-retail")]
pub(crate) fn assert_retired(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    for symbol in REMOVED_MEMBERS {
        env.exec(&format!(
            r#"
            local namespace, member = string.match("{symbol}", "^([^.]+)%.(.+)$")
            local api = _G[namespace]
            if namespace == "C_Social" then
                assert(api == nil, "Retail has no C_Social table")
                return
            end
            assert(type(api) == "table", namespace)
            assert(rawget(api, member) == nil, "{symbol} raw")
            assert(api[member] == nil, "{symbol} lookup")
            assert(api[member] == nil, "{symbol} repeat")
            "#
        ))
        .unwrap();
    }
}

#[test]
#[cfg(feature = "client-retail")]
fn patch_8_1_5_unused_members_stay_absent() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    assert_retired(&env);
}

/// The API documentation of these clients has the function, and the area POI pin of the stock map calls it.
#[test]
#[cfg(classic_client_api)]
fn classic_clients_give_the_minutes_left_of_an_area_poi() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    crate::common::area_points::supply_area_points(&env);
    let (minutes, permanent): (i32, i32) = env
        .eval(
            "return C_AreaPoiInfo.GetAreaPOITimeLeft(7001), select('#', C_AreaPoiInfo.GetAreaPOITimeLeft(7000))",
        )
        .unwrap();
    assert_eq!((minutes, permanent), (60, 0));
}

#[cfg(classic_client_api)]
fn area_poi_timed(area_poi_id: i32) -> (i32, bool) {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.eval(&format!(
        "return select('#', C_AreaPoiInfo.IsAreaPOITimed({area_poi_id})), C_AreaPoiInfo.IsAreaPOITimed({area_poi_id})"
    ))
    .unwrap()
}

/// Eastwall Tower has a condition with a world state expression on Mists and Era.
#[test]
#[cfg(classic_client_api)]
fn classic_clients_know_a_timed_area_poi() {
    assert_eq!(area_poi_timed(1749), (1, true));
}

#[test]
#[cfg(classic_client_api)]
fn classic_clients_know_an_area_poi_without_a_timer() {
    assert_eq!(area_poi_timed(1), (1, false));
}

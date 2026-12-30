//! Garrison buildings and the requests of the architect. Contract: `docs/specs/garrison-state.md`.
#![cfg(feature = "retail-12-1-5")]

use wow_ui_sim::lua_api::WowLuaEnv;

const PRELUDE: &str = r##"
    -- Stock Lua brings `tostringall`; this environment has none.
    function words(...)
        local parts = {}
        for i = 1, select("#", ...) do parts[i] = tostring((select(i, ...))) end
        return table.concat(parts, " ")
    end
    seen = {}
    local listener = CreateFrame("Frame")
    for _, event in ipairs({"GARRISON_BUILDING_PLACED", "GARRISON_BUILDING_REMOVED",
        "GARRISON_BUILDING_ACTIVATED", "GARRISON_UPDATE", "GARRISON_ARCHITECT_CLOSED"}) do
        listener:RegisterEvent(event)
    end
    listener:SetScript("OnEvent", function(_, event, ...)
        seen[#seen + 1] = words((event:gsub("^GARRISON_", "")), ...)
    end)
    function take_seen()
        local text = table.concat(seen, ", ")
        seen = {}
        return text
    end
"##;

/// A Horde garrison of level 1 with the Forge (60, 117, 118) on the small plot 18.
fn garrison(owned: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        // Index 1 of the race table is the Orc.
        sim.player.race_index = 1;
        sim.player.money = 10_000_000;
        sim.currency_info.get_mut(&824).unwrap().quantity = 1_000;
    }
    env.exec(PRELUDE).unwrap();
    env.exec(&format!(
        r#"A_Admin.SetGarrisonArchitectSnapshot([[{{
            "level":1,"mapTextureKit":"Garr_Map_Frostfire1_H","townHallX":0,"townHallY":0,
            "sizes":[{{"id":12,"name":"S"}},{{"id":13,"name":"M"}},{{"id":14,"name":"L"}}],
            "buildings":[],"materialUpgradeCost":200,"goldUpgradeCost":0,"canUpgrade":true,
            "knownPlans":[60,117],"ownedBuildings":[{owned}]}}]])"#
    ))
    .unwrap();
    env
}

const FORGE: &str = r#"{"buildingID":60,"uiTab":12,"plotID":18}"#;

fn text(env: &WowLuaEnv, code: &str) -> String {
    env.eval(code).unwrap()
}

fn resources(env: &WowLuaEnv) -> (i32, i64) {
    let sim = env.state().borrow();
    (sim.currency_info[&824].quantity, sim.player.money)
}

#[test]
fn building_details_come_from_the_catalogue() {
    let env = garrison(FORGE);
    let details = text(
        &env,
        r##"
        local id, name, _, _, _, rank, currency, cost, gold, time, needsPlan, prebuilt, specs,
            levels, canUpgrade, isMax = C_Garrison.GetBuildingInfo(60)
        return words(name, rank, currency, cost, gold, time, needsPlan,
            prebuilt, #specs, table.concat(levels, "/"), canUpgrade, isMax)"##,
    );
    assert_eq!(
        details,
        "The Forge 1 824 50 150 1 hr false false 0 60/117/118 true false"
    );
    let upgrade = text(
        &env,
        r##"
        local id, name, _, _, rank, currency, cost, gold, time = C_Garrison.GetBuildingUpgradeInfo(117)
        return words(id, name, rank, currency, cost, gold, time,
            select("#", C_Garrison.GetBuildingUpgradeInfo(117)),
            select("#", C_Garrison.GetBuildingUpgradeInfo(118)))"##,
    );
    assert_eq!(upgrade, "118 The Forge 3 824 300 500 1 hr 10 0");
    let plots = text(
        &env,
        r##"local fits = {}
        for _, id in ipairs(C_Garrison.GetBuildingsForPlot(18)) do fits[id] = true end
        return words(fits[60],
            C_Garrison.GetTabForPlot(18), select("#", C_Garrison.GetTabForPlot(-1)),
            select("#", C_Garrison.GetOwnedBuildingInfo(18)),
            select("#", C_Garrison.GetOwnedBuildingInfo(23)))"##,
    );
    assert_eq!(plots, "true 12 0 25 0");
}

#[test]
fn a_placed_building_is_built_then_activated() {
    let env = garrison("");
    env.exec("C_Garrison.PlaceBuilding(18, 60)").unwrap();
    assert_eq!(resources(&env), (950, 8_500_000));
    assert_eq!(text(&env, "return take_seen()"), "BUILDING_PLACED 18 true");
    let construction = r##"
        local seconds, shown = C_Garrison.GetBuildingTimeRemaining(18)
        local isBuilding, _, duration, _, canActivate = select(21, C_Garrison.GetOwnedBuildingInfo(18))
        return words(seconds > 3590 and seconds <= 3600, isBuilding, duration, canActivate)"##;
    assert_eq!(text(&env, construction), "true true 3600 false");
    env.exec("C_Garrison.SetBuildingActive(18)").unwrap();
    assert_eq!(text(&env, "return take_seen()"), "");

    let finished = r#"{"buildingID":60,"uiTab":12,"plotID":18,"startTime":1,"active":false}"#;
    let env = garrison(finished);
    env.exec("C_Garrison.SetBuildingActive(18)").unwrap();
    assert_eq!(text(&env, "return take_seen()"), "BUILDING_ACTIVATED 18 60");
}

#[test]
fn a_cancelled_upgrade_gives_the_cost_and_the_old_level_back() {
    let env = garrison(FORGE);
    env.exec("C_Garrison.UpgradeBuilding(18)").unwrap();
    assert_eq!(resources(&env), (900, 7_000_000));
    env.exec("C_Garrison.CancelConstruction(18)").unwrap();
    assert_eq!(resources(&env), (1_000, 10_000_000));
    let after = "return take_seen() .. ' ' .. C_Garrison.GetOwnedBuildingInfoAbbrev(18)";
    assert_eq!(
        text(&env, after),
        "BUILDING_PLACED 18 true, BUILDING_PLACED 18 false 60"
    );
}

#[test]
fn refused_requests_change_nothing() {
    let env = garrison(FORGE);
    env.exec(
        r#"
        C_Garrison.PlaceBuilding(23, 60) -- a large plot, and the Forge stands already
        C_Garrison.PlaceBuilding(18, 118) -- no plan
        C_Garrison.CancelConstruction(18) -- nothing is under construction
        C_Garrison.SwapBuildings(18, 23) -- different categories"#,
    )
    .unwrap();
    assert_eq!(resources(&env), (1_000, 10_000_000));
    assert_eq!(text(&env, "return take_seen()"), "");
}

#[test]
fn the_garrison_reaches_the_next_level_of_its_site() {
    let env = garrison(FORGE);
    env.exec("C_Garrison.UpgradeGarrison(1)").unwrap();
    let after = text(
        &env,
        r##"
        local level, kit = C_Garrison.GetGarrisonInfo(2)
        local cost, gold = C_Garrison.GetGarrisonUpgradeCost(1)
        return words(level, kit, #C_Garrison.GetPlots(1), cost, gold,
            C_Garrison.CanUpgradeGarrison(1), take_seen())"##,
    );
    assert_eq!(after, "2 Garr_Map_Frostfire2_H 7 2000 5000 false UPDATE");
    assert_eq!(resources(&env), (800, 10_000_000));
}

#[test]
fn places_and_the_architect_window() {
    let env = garrison("");
    let where_am_i = "return words(C_Garrison.HasGarrison(2), \
        C_Garrison.HasGarrison(3), C_Garrison.IsOnGarrisonMap(), C_Garrison.IsOnShipyardMap())";
    assert_eq!(text(&env, where_am_i), "true false false false");
    {
        let mut sim = env.state().borrow_mut();
        sim.world.instance_id = 1152;
        sim.world.sub_zone_name = "Frostwall Shipyard".to_owned();
        sim.active_player_interactions.insert(30);
    }
    assert_eq!(text(&env, where_am_i), "true false true true");
    env.exec("C_Garrison.CloseArchitect() C_Garrison.CloseArchitect()")
        .unwrap();
    assert_eq!(text(&env, "return take_seen()"), "ARCHITECT_CLOSED");
}

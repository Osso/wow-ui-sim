//! The stock taxi window of Mists, Era and Anniversary over the client's own flight
//! masters. The expected slots, fares and places come from the `TaxiNodes`, `TaxiPath`,
//! `TaxiPathNode` and `UiMapAssignment` rows.
#![cfg(classic_client_api)]

use crate::common::{event_log, panel_fixtures};
use wow_ui_sim::lua_api::WowLuaEnv;

const STORMWIND: u32 = 2;
/// Auberdine; on Mists Lor'danel.
const DARKSHORE: u32 = 26;
const ORGRIMMAR: u32 = 23;
/// `Enum.PlayerInteractionType.TaxiNode`.
const SHOW_EVENT: &str = "PLAYER_INTERACTION_MANAGER_FRAME_SHOW|6";

const MAP_TEXTURE: &str = "return (TaxiFrame.InsetBg or TaxiMap):GetTexture()";
const TAXI_MAP_0: i32 = 137028;
const TAXI_MAP_1: i32 = 137029;

/// A destination that takes more than one hop from Darkshore: slot, name, fare, route.
const FAR: (u32, &str, u32, &str) = if cfg!(feature = "client-mists") {
    (20, "Forest Song, Ashenvale", 1390, "1>23 23>19 19>20")
} else {
    (
        16,
        "Marshal's Refuge, Un'Goro Crater",
        2590,
        "1>9 9>15 15>16",
    )
};

/// The time to the first node of the route: Feathermoon 14167 yards, on Mists Grove of the
/// Ancients 2763.
const FIRST_NODE_SECONDS: i32 = if cfg!(feature = "client-mists") {
    93
} else {
    473
};

fn open_env() -> WowLuaEnv {
    let env = panel_fixtures::setup_env();
    panel_fixtures::clear_recorded_lua_errors(&env);
    event_log::install(&env);
    env
}

fn run(env: &WowLuaEnv, step: &str) {
    env.exec(step).expect("Lua step");
    let errors = panel_fixtures::recorded_lua_errors(env);
    assert!(errors.is_empty(), "Lua errors: {errors:?}");
}

fn open_at(env: &WowLuaEnv, node: u32) {
    run(env, &format!("A_Admin.OpenFlightMaster({node})"));
    assert!(env.eval::<bool>("return TaxiFrame:IsVisible()").unwrap());
}

/// The received events of the taxi window, in order.
fn taxi_events(env: &WowLuaEnv) -> Vec<String> {
    const NAMES: [&str; 9] = [
        "PLAYER_INTERACTION_MANAGER_FRAME_SHOW",
        "TAXIMAP_OPENED",
        "UI_ERROR_MESSAGE",
        "PLAYER_MONEY",
        "TAXIMAP_CLOSED",
        "PLAYER_CONTROL_LOST",
        "ZONE_CHANGED",
        "ZONE_CHANGED_NEW_AREA",
        "PLAYER_CONTROL_GAINED",
    ];
    let mut events = event_log::take(env);
    events.retain(|line| NAMES.contains(&line.split('|').next().unwrap()));
    events
}

#[test]
fn stock_window_shows_the_flight_masters_of_the_client() {
    let env = open_env();
    open_at(&env, STORMWIND);
    assert_eq!(taxi_events(&env), [SHOW_EVENT, "TAXIMAP_OPENED|1"]);
    assert_eq!(env.eval::<i32>(MAP_TEXTURE).unwrap(), TAXI_MAP_0);
    run(
        &env,
        r#"
        assert(NumTaxiNodes() == (TaxiFrame.InsetBg and 69 or 20), NumTaxiNodes())
        local names = {}
        for slot = 1, NumTaxiNodes() do names[TaxiNodeName(slot)] = TaxiNodeGetType(slot) end
        -- World map 530 has the Blood Elf lands; Mists shows them on this map.
        assert(names["Shattered Sun Staging Area"] == (TaxiFrame.InsetBg and "REACHABLE" or nil))
        assert(not names["Honor Hold, Hellfire Peninsula"])
        assert(TaxiNodeName(1) == "Stormwind, Elwynn" and TaxiNodeGetType(1) == "CURRENT")
        assert(TaxiNodeName(4) == "Ironforge, Dun Morogh" and TaxiNodeGetType(4) == "REACHABLE")
        assert(TaxiNodeCost(4) == 50 and TaxiIsDirectFlight(4))
        local x, y = TaxiNodePosition(4)
        local expectedX, expectedY = .508, .4881
        if TaxiFrame.InsetBg then expectedX, expectedY = .4662, .5935 end
        assert(math.abs(x - expectedX) < .0001 and math.abs(y - expectedY) < .0001, x .. " " .. y)
        local point, map, corner, px, py = TaxiButton4:GetPoint(1)
        assert(TaxiButton4:IsVisible() and corner == "BOTTOMLEFT")
        assert(px == floor(x * TAXI_MAP_WIDTH + .5) and py == floor((1 - y) * TAXI_MAP_HEIGHT + .5))
        assert(TaxiButton4:GetBottom() > TaxiButton1:GetTop(), "Ironforge is north of Stormwind")
        "#,
    );
}

/// The Mists window has the title `FLIGHT_MAP` and no portrait.
#[cfg(not(feature = "client-mists"))]
#[test]
fn window_has_the_name_and_the_portrait_of_the_flight_master() {
    let env = open_env();
    open_at(&env, STORMWIND);
    run(
        &env,
        r#"
        assert(TaxiMerchant:GetText() == "Flight Master", TaxiMerchant:GetText())
        assert(TaxiPortrait:GetTexture())
        HideUIPanel(TaxiFrame)
        assert(not UnitExists("npc") and not UnitName("npc"))
        A_Admin.SetInteractionNPC(Enum.PlayerInteractionType.TaxiNode, "Dungar Longdrink", 352)
        "#,
    );
    open_at(&env, STORMWIND);
    run(
        &env,
        r#"
        assert(TaxiMerchant:GetText() == "Dungar Longdrink", TaxiMerchant:GetText())
        assert(UnitGUID("npc"):find("-352-", 1, true))
        "#,
    );
}

#[test]
fn hover_shows_the_fare_and_each_hop_of_the_route() {
    let env = open_env();
    open_at(&env, DARKSHORE);
    assert_eq!(env.eval::<i32>(MAP_TEXTURE).unwrap(), TAXI_MAP_1);
    let (slot, name, fare, route) = FAR;
    run(
        &env,
        &format!(
            r#"
            local slot = {slot}
            assert(TaxiNodeName(slot) == "{name}" and TaxiNodeCost(slot) == {fare})
            local hops = {{}}
            for hop = 1, GetNumRoutes(slot) do
                hops[hop] = TaxiGetNodeSlot(slot, hop, true) .. ">" .. TaxiGetNodeSlot(slot, hop, false)
            end
            assert(table.concat(hops, " ") == "{route}", table.concat(hops, " "))
            local button = _G["TaxiButton" .. slot]
            button:GetScript("OnEnter")(button)
            assert(GameTooltip:IsShown() and GameTooltipTextLeft1:GetText() == "{name}")
            assert(TaxiRoute3:IsShown() and not (TaxiRoute4 and TaxiRoute4:IsShown()))
            button:GetScript("OnLeave")(button)
            assert(not GameTooltip:IsShown())
            "#
        ),
    );
}

#[test]
fn unlearned_node_is_distant_and_carries_no_route() {
    let env = open_env();
    run(
        &env,
        &format!("A_Admin.OpenFlightMaster({STORMWIND}, {{ 6 }})"),
    );
    run(
        &env,
        r#"
        assert(TaxiNodeName(4) == "Ironforge, Dun Morogh" and TaxiNodeGetType(4) == "DISTANT")
        assert(GetNumRoutes(4) == 0 and TaxiNodeName(5) == "Menethil Harbor, Wetlands")
        -- Without Ironforge only Mists has another way to Menethil.
        if TaxiFrame.InsetBg then
            assert(TaxiNodeGetType(5) == "REACHABLE" and TaxiNodeCost(5) == 1170)
        else
            assert(TaxiNodeGetType(5) == "UNREACHABLE")
        end
        "#,
    );
}

#[test]
fn flight_takes_the_fare_and_closes_the_window() {
    let env = open_env();
    run(&env, "A_Admin.SetMoney(80)");
    open_at(&env, STORMWIND);
    taxi_events(&env);
    run(&env, "TaxiButton4:Click()");
    env.process_timers().expect("taxi departure");
    assert_eq!(
        taxi_events(&env),
        ["PLAYER_MONEY", "TAXIMAP_CLOSED", "PLAYER_CONTROL_LOST"]
    );
    run(
        &env,
        r#"
        assert(GetMoney() == 30, GetMoney())
        assert(UnitOnTaxi("player") and not TaxiFrame:IsVisible())
        "#,
    );
}

/// Ironforge: 7747 yards of path, on Mists 6457, at 30 yards a second.
#[test]
fn flight_ends_at_the_destination_after_the_time_of_its_path() {
    let (seconds, ironforge) = if cfg!(feature = "client-mists") {
        (215, 87)
    } else {
        (258, 1455)
    };
    let env = open_env();
    run(&env, "A_Admin.SetManualClock(0) A_Admin.SetMoney(80)");
    open_at(&env, STORMWIND);
    run(&env, "TaxiButton4:Click()");
    env.process_timers().expect("taxi departure");
    taxi_events(&env);

    run(&env, &format!("A_Admin.AdvanceTime({seconds})"));
    env.fire_on_update(0.1).expect("frame in the air");
    assert!(taxi_events(&env).is_empty());
    run(
        &env,
        r#"assert(UnitOnTaxi("player") and not HasFullControl())"#,
    );

    run(&env, "A_Admin.AdvanceTime(1)");
    env.fire_on_update(0.1).expect("frame of the landing");
    assert_eq!(
        taxi_events(&env),
        ["ZONE_CHANGED_NEW_AREA", "PLAYER_CONTROL_GAINED"]
    );
    run(
        &env,
        &format!(
            r#"
            assert(not UnitOnTaxi("player") and HasFullControl())
            assert(GetRealZoneText() == "Ironforge", GetRealZoneText())
            local map = C_Map.GetBestMapForUnit("player")
            assert(map == {ironforge}, map)
            local x, y = C_Map.GetPlayerMapPosition(map, "player"):GetXY()
            assert(math.abs(x - .555) < .01 and math.abs(y - .478) < .01, x .. " " .. y)
            "#
        ),
    );
    open_at(&env, 6);
}

#[test]
fn early_landing_ends_the_flight_at_the_next_node_of_the_route() {
    let (slot, _, fare, route) = FAR;
    let next = route.split(['>', ' ']).nth(1).unwrap();
    let env = open_env();
    run(
        &env,
        &format!("A_Admin.SetManualClock(0) A_Admin.SetMoney({fare})"),
    );
    open_at(&env, DARKSHORE);
    let node: String = env.eval(&format!("return TaxiNodeName({next})")).unwrap();
    run(&env, &format!("TaxiButton{slot}:Click()"));
    env.process_timers().expect("taxi departure");
    run(&env, "A_Admin.AdvanceTime(10) TaxiRequestEarlyLanding()");
    env.fire_on_update(0.1).expect("frame of the request");
    run(&env, r#"assert(UnitOnTaxi("player"))"#);

    let mut seconds = 10;
    while env.eval::<bool>("return UnitOnTaxi('player')").unwrap() {
        run(&env, "A_Admin.AdvanceTime(1)");
        env.fire_on_update(0.1).expect("frame in the air");
        seconds += 1;
        assert!(seconds < 600, "no landing");
    }
    let zone: String = env.eval("return GetRealZoneText()").unwrap();
    assert_eq!(node.rsplit(", ").next().unwrap(), zone);
    assert_eq!(seconds, FIRST_NODE_SECONDS, "{node}");
}

#[test]
fn flight_without_the_fare_shows_the_error_and_keeps_the_window() {
    let env = open_env();
    run(&env, "A_Admin.SetMoney(49)");
    open_at(&env, STORMWIND);
    taxi_events(&env);
    run(&env, "TaxiButton4:Click()");
    env.process_timers().expect("no taxi departure");
    let error: String = env
        .eval("return 'UI_ERROR_MESSAGE|' .. LE_GAME_ERR_TAXINOTENOUGHMONEY .. '|' .. ERR_TAXINOTENOUGHMONEY")
        .unwrap();
    assert_eq!(taxi_events(&env), [error]);
    run(
        &env,
        r#"assert(GetMoney() == 49 and not UnitOnTaxi("player") and TaxiFrame:IsVisible())"#,
    );
}

#[test]
fn closed_window_can_open_at_another_flight_master() {
    let env = open_env();
    open_at(&env, STORMWIND);
    taxi_events(&env);
    run(&env, "HideUIPanel(TaxiFrame)");
    assert_eq!(taxi_events(&env), ["TAXIMAP_CLOSED"]);
    open_at(&env, DARKSHORE);
    assert_eq!(env.eval::<i32>(MAP_TEXTURE).unwrap(), TAXI_MAP_1);
}

#[test]
fn flight_master_of_the_other_faction_is_refused() {
    let env = open_env();
    let refused = format!("return pcall(A_Admin.OpenFlightMaster, {ORGRIMMAR})");
    assert!(!env.eval::<bool>(&refused).unwrap());
    assert!(!env.eval::<bool>("return TaxiFrame:IsShown()").unwrap());
}

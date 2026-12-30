//! Garrison work orders. Contract: `docs/specs/garrison-state.md`.
#![cfg(feature = "retail-12-1-5")]

use wow_ui_sim::lua_api::WowLuaEnv;

/// Order 123 belongs to container 58, the Forge of the Horde: four hours for each order.
const FORGE_ORDER: u32 = 123;
const FORGE_CONTAINER: u32 = 58;
const FORGE_LEVEL_2: u32 = 117;

const PRELUDE: &str = r##"
    seen = {}
    local listener = CreateFrame("Frame")
    for _, event in ipairs({"SHIPMENT_CRAFTER_OPENED", "SHIPMENT_CRAFTER_INFO", "SHIPMENT_UPDATE",
        "SHIPMENT_CRAFTER_CLOSED", "GARRISON_LANDINGPAGE_SHIPMENTS"}) do
        listener:RegisterEvent(event)
    end
    listener:SetScript("OnEvent", function(_, event, ...)
        local parts = {event}
        for i = 1, select("#", ...) do parts[i + 1] = tostring((select(i, ...))) end
        seen[#seen + 1] = table.concat(parts, " ")
    end)
    function take_seen()
        local text = table.concat(seen, "\n")
        seen = {}
        return text
    end
"##;

fn horde_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    // Index 1 of the race table is the Orc.
    env.state().borrow_mut().player.race_index = 1;
    env.exec(PRELUDE).unwrap();
    env
}

/// The server answers after the caller, at the next timer pass.
fn request_landing_info(env: &WowLuaEnv) {
    env.exec("C_Garrison.RequestLandingPageShipmentInfo()")
        .unwrap();
    assert_eq!(env.eval::<String>("return take_seen()").unwrap(), "");
    env.process_timers().unwrap();
    assert_eq!(
        env.eval::<String>("return take_seen()").unwrap(),
        "GARRISON_LANDINGPAGE_SHIPMENTS"
    );
}

fn own_forge(env: &WowLuaEnv) {
    env.exec(&format!(
        r#"A_Admin.SetGarrisonArchitectSnapshot([[{{
            "level":2,"mapTextureKit":"","townHallX":0,"townHallY":0,
            "sizes":[{{"id":1,"name":"S"}},{{"id":2,"name":"M"}},{{"id":3,"name":"L"}}],
            "buildings":[],"materialUpgradeCost":0,"goldUpgradeCost":0,"canUpgrade":false,
            "ownedBuildings":[{{"buildingID":{FORGE_LEVEL_2},"uiTab":1,"plotID":18}}]}}]])"#
    ))
    .unwrap();
}

#[test]
fn without_an_npc_the_reads_have_their_absent_results() {
    let env = horde_env();
    let counts: String = env
        .eval(
            r##"return table.concat({
                select("#", C_Garrison.GetNumPendingShipments()),
                select("#", C_Garrison.GetPendingShipmentInfo(1)),
                select("#", C_Garrison.GetShipmentItemInfo()),
                select("#", C_Garrison.GetShipmentContainerInfo()),
                C_Garrison.GetNumShipmentReagents(), C_Garrison.GetNumShipmentCurrencies(),
                C_Garrison.GetLandingPageShipmentCount(),
                select("#", C_Garrison.GetLooseShipments(77)),
                #C_Garrison.GetLooseShipments(3)}, " ")"##,
        )
        .unwrap();
    assert_eq!(counts, "0 0 0 2 0 0 0 0 0");
}

#[test]
fn a_missing_number_is_a_usage_error() {
    let env = horde_env();
    let text: String = env
        .eval("return (select(2, pcall(C_Garrison.GetPendingShipmentInfo)))")
        .unwrap();
    assert!(text.contains("Usage: C_Garrison.GetPendingShipmentInfo(index)"));
}

#[test]
fn the_landing_page_shows_the_orders_of_its_last_request() {
    let env = horde_env();
    own_forge(&env);
    let read = format!(
        "local name, _, most, ready, total, _, seconds, left = \
            C_Garrison.GetLandingPageShipmentInfo({FORGE_LEVEL_2}) \
        return table.concat({{name, most, tostring(ready), tostring(total), tostring(seconds), \
            tostring(left)}}, '|')"
    );
    // The first order ended an hour ago, so the second one has three hours left.
    env.exec(&format!(
        "local start = GetServerTime() - 5 * 3600 + 30
         A_Admin.AddGarrisonShipment({FORGE_ORDER}, start)
         A_Admin.AddGarrisonShipment({FORGE_ORDER}, start)"
    ))
    .unwrap();
    assert_eq!(
        env.eval::<String>(&read).unwrap(),
        "The Forge|14|nil|nil|nil|nil"
    );
    request_landing_info(&env);
    assert_eq!(
        env.eval::<String>(&read).unwrap(),
        "The Forge|14|1|2|14400|3 hr"
    );
}

#[test]
fn a_collected_order_leaves_the_landing_page_at_the_next_request() {
    let env = horde_env();
    env.exec(&format!(
        "A_Admin.AddGarrisonShipment({FORGE_ORDER}, GetServerTime() - 86400)"
    ))
    .unwrap();
    request_landing_info(&env);
    env.exec(&format!(
        "A_Admin.CollectGarrisonShipments({FORGE_CONTAINER})"
    ))
    .unwrap();
    let count = "return C_Garrison.GetLandingPageShipmentCount()";
    assert_eq!(env.eval::<f64>(count).unwrap(), 1.0);
    request_landing_info(&env);
    assert_eq!(env.eval::<f64>(count).unwrap(), 0.0);
}

#[test]
fn an_order_takes_its_reagents_and_waits_for_the_one_before_it() {
    let env = horde_env();
    own_forge(&env);
    env.exec(&format!("A_Admin.OpenGarrisonShipments({FORGE_ORDER}, 18)"))
        .unwrap();
    assert_eq!(
        env.eval::<String>("return take_seen()").unwrap(),
        "SHIPMENT_CRAFTER_OPENED 58\nSHIPMENT_CRAFTER_INFO 1 0 14 0 18"
    );
    // Nothing happens without the reagents.
    env.exec("C_Garrison.RequestShipmentCreation(2)").unwrap();
    assert_eq!(env.eval::<String>("return take_seen()").unwrap(), "");
    env.exec(
        "local _, _, _, needed, _, item = C_Garrison.GetShipmentReagentInfo(1)
         A_Admin.AddBagItem(0, 1, item, 2 * needed + 1)
         C_Garrison.RequestShipmentCreation(2)",
    )
    .unwrap();
    assert_eq!(
        env.eval::<String>("return take_seen()").unwrap(),
        "SHIPMENT_UPDATE true false"
    );
    let left: String = env
        .eval(
            "local _, _, _, _, quantity = C_Garrison.GetShipmentReagentInfo(1)
             local first = select(7, C_Garrison.GetPendingShipmentInfo(1))
             local last = select(7, C_Garrison.GetPendingShipmentInfo(2))
             return table.concat({C_Garrison.GetNumPendingShipments(), quantity, last - first}, ' ')",
        )
        .unwrap();
    assert_eq!(left, "2 1 14400");
    env.exec("C_Garrison.CloseTradeskillCrafter()").unwrap();
    let closed: String = env
        .eval("return take_seen() .. select('#', C_Garrison.GetNumPendingShipments())")
        .unwrap();
    assert_eq!(closed, "SHIPMENT_CRAFTER_CLOSED0");
}

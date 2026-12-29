//! Functions of the client that stock XML names in `function="..."`.
//! Contract: docs/specs/named-script-functions.md.

use wow_ui_sim::lua_api::WowLuaEnv;

/// The client functions among the names in the stock XML of the main UI.
const NAMED: &[&str] = &[
    "OfferPetition",
    "TurnInGuildCharter",
    "SignPetition",
    "RequestBattlefieldScoreData",
    "VehicleAimUpStart",
    "VehicleAimUpStop",
    "VehicleAimDownStart",
    "VehicleAimDownStop",
];

#[test]
fn the_client_functions_that_stock_xml_names_exist() {
    let env = WowLuaEnv::new().unwrap();
    let own: &[&str] = match (cfg!(feature = "client-wrath"), cfg!(modern_retail_api)) {
        (true, _) => &["ConvertToRaid", "CancelSkillUps"],
        (_, false) => &["ConvertToRaid"],
        (_, true) => &[],
    };
    for name in NAMED.iter().chain(own) {
        env.exec(&format!("assert(type({name}) == 'function', '{name}')"))
            .unwrap();
        env.exec(&format!(
            "assert(not pcall(coroutine.create, {name}), '{name} is native')"
        ))
        .unwrap();
    }
    if cfg!(modern_retail_api) {
        env.exec("assert(ConvertToRaid == nil, 'only C_PartyInfo has it')")
            .unwrap();
    }
}

#[cfg(not(modern_retail_api))]
#[test]
fn convert_to_raid_changes_the_group_and_reports_it_once() {
    let event = if cfg!(feature = "client-wrath") {
        "RAID_ROSTER_UPDATE"
    } else {
        "GROUP_ROSTER_UPDATE"
    };
    let env = WowLuaEnv::new().unwrap();
    env.exec(&format!(
        r#"
        Rosters = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("{event}")
        frame:SetScript("OnEvent", function() Rosters = Rosters + 1 end)
        assert(select('#', ConvertToRaid()) == 0)
        assert(Rosters == 0, "no group to convert")
        A_Admin.SetPartySize(2)
        A_Admin.SetPartyMember(1, "Thrynn", 1, 20)
        Rosters = 0
        "#
    ))
    .unwrap();
    assert_ne!(env.state().borrow().party_is_raid, Some(true));
    env.exec("ConvertToRaid(); assert(Rosters == 1, 'one report: ' .. Rosters)")
        .unwrap();
    assert_eq!(env.state().borrow().party_is_raid, Some(true));
    assert_eq!(env.state().borrow().party_members.len(), 1);
    env.exec("ConvertToRaid(); assert(Rosters == 1, 'it is a raid already')")
        .unwrap();
}

const COUNT_SCORES: &str = r#"
    Scores = 0
    local frame = CreateFrame("Frame")
    frame:RegisterEvent("UPDATE_BATTLEFIELD_SCORE")
    frame:SetScript("OnEvent", function() Scores = Scores + 1 end)
"#;

/// The score window asks on every `OnUpdate`; only new scores are reported.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn a_score_request_reports_new_scores_once() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(COUNT_SCORES).unwrap();
    env.exec(
        r#"
        A_Admin.SetBattlefieldScoreboard([[{"stage":5,"teams":[{},{}]}]])
        Scores = 0
        assert(select('#', RequestBattlefieldScoreData()) == 0)
        assert(Scores == 1, "new scores: " .. Scores)
        RequestBattlefieldScoreData()
        assert(Scores == 1, "nothing new: " .. Scores)
        "#,
    )
    .unwrap();
}

/// These clients have no score table, so there is nothing to report.
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn a_score_request_without_scores_reports_nothing() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(COUNT_SCORES).unwrap();
    env.exec("assert(select('#', RequestBattlefieldScoreData()) == 0); assert(Scores == 0)")
        .unwrap();
}

/// No stock definition, and not in the wowless list of the client: the client warns too.
#[cfg(not(feature = "client-wrath"))]
const UNKNOWN_IN_THE_CLIENT: &[&str] = &[
    "AchievementShield_OnLoad",
    "GarrisonMissionPageEnvironment_OnEnter",
    "GarrisonMissionPageFollowerFrame_OnDragStart",
    "GarrisonMissionPageFollowerFrame_OnDragStop",
    "GarrisonMissionPageFollowerFrame_OnEnter",
    "GarrisonMissionPageFollowerFrame_OnLeave",
    "GarrisonMissionPageFollowerFrame_OnMouseUp",
    "GarrisonMissionPageFollowerFrame_OnReceiveDrag",
    "StoreFrameBrowseQuantitySelectButton_OnClick",
];

/// The warnings of the login, as the client reports them. Wrath sends none: its text is UNKNOWN.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_login_names_no_unknown_function() {
    crate::common::with_timeout(120, || {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            Warnings, UnknownFunctions = 0, {}
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("LUA_WARNING")
            frame:SetScript("OnEvent", function(_, _, message)
                Warnings = Warnings + 1
                local name = message:match("Unknown function (%S+) in element")
                if name then UnknownFunctions[#UnknownFunctions + 1] = name end
            end)
            "#,
        )
        .unwrap();
        crate::common::load_game_startup_inventory(&env);
        env.fire_on_update(0.016).unwrap();
        let warnings: i32 = env.eval("return Warnings").unwrap();
        assert!(warnings < 100, "one frame delivers at most 100 warnings");
        let names: String = env
            .eval("return table.concat(UnknownFunctions, '\n')")
            .unwrap();
        let new: Vec<&str> = names
            .lines()
            .filter(|name| !UNKNOWN_IN_THE_CLIENT.contains(name))
            .collect();
        assert!(new.is_empty(), "{new:?}");
    });
}

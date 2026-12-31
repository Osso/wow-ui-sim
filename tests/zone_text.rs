//! Zone-text getters — canonical WoW fallback behaviour, SimState-backed.

use wow_ui_sim::lua_api::WowLuaEnv;

fn zone_text(env: &WowLuaEnv) -> (String, String, String, String) {
    env.eval(
        r#"
        return GetZoneText(), GetSubZoneText(),
               GetMinimapZoneText(), GetRealZoneText()
        "#,
    )
    .unwrap()
}

#[test]
fn defaults_match_sim_seed_state() {
    // The four zone probes name the area at the start position of the player.
    let (start_zone, start_sub_zone) =
        if wow_ui_sim::client_profile::ACTIVE.starts_in_elwynn_forest() {
            ("Elwynn Forest", "Goldshire")
        } else if cfg!(feature = "client-wowforever") {
            ("Westfall", "Sentinel Hill")
        } else if cfg!(feature = "client-wrath") {
            ("Stormwind City", "Trade District")
        } else {
            ("Dornogal", "The Forgegrounds")
        };
    let env = WowLuaEnv::new().unwrap();
    let (zone, sub, mini, real) = zone_text(&env);
    assert_eq!(zone, start_zone);
    assert_eq!(sub, start_sub_zone);
    assert_eq!(
        mini, start_sub_zone,
        "minimap prefers sub-zone when populated"
    );
    assert_eq!(real, start_zone);
}

#[test]
fn set_zone_updates_zone_and_real_zone() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"A_Admin.SetZone("Durotar", 14)"#).unwrap();
    env.exec(r#"A_Admin.SetSubZone("")"#).unwrap();
    let (zone, sub, mini, real) = zone_text(&env);
    assert_eq!(zone, "Durotar");
    assert_eq!(sub, "");
    assert_eq!(mini, "Durotar", "minimap falls back to zone when sub empty");
    assert_eq!(real, "Durotar", "not in instance → real matches zone");
}

#[test]
fn a_new_zone_has_no_subzone() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"A_Admin.SetSubZone("Old Town") A_Admin.SetZone("Durotar", 14)"#)
        .unwrap();
    let (zone, sub, mini, _) = zone_text(&env);
    assert_eq!((&*zone, &*sub, &*mini), ("Durotar", "", "Durotar"));
}

#[test]
fn an_area_id_gives_the_names_and_the_zone() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        ZoneEvents = {}
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("ZONE_CHANGED")
        watcher:RegisterEvent("ZONE_CHANGED_NEW_AREA")
        watcher:SetScript("OnEvent", function(_, event) table.insert(ZoneEvents, event) end)
        A_Admin.SetZone(40)
        "#,
    )
    .unwrap();
    let (zone, sub, _, _) = zone_text(&env);
    assert_eq!((&*zone, &*sub), ("Westfall", ""));
    env.exec("A_Admin.SetSubZone(108)").unwrap();
    let (zone, sub, _, _) = zone_text(&env);
    assert_eq!((&*zone, &*sub), ("Westfall", "Sentinel Hill"));
    env.exec("A_Admin.SetSubZone(87)").unwrap();
    let (zone, sub, _, _) = zone_text(&env);
    assert_eq!((&*zone, &*sub), ("Elwynn Forest", "Goldshire"));
    let events: String = env.eval(r#"return table.concat(ZoneEvents, " ")"#).unwrap();
    assert_eq!(
        events,
        "ZONE_CHANGED_NEW_AREA ZONE_CHANGED ZONE_CHANGED_NEW_AREA"
    );
    assert!(env.exec("A_Admin.SetZone(999999)").is_err());
}

#[test]
fn set_sub_zone_drives_subzone_and_minimap() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"A_Admin.SetZone("Durotar", 14)"#).unwrap();
    env.exec(r#"A_Admin.SetSubZone("Razor Hill")"#).unwrap();
    let (zone, sub, mini, real) = zone_text(&env);
    assert_eq!(zone, "Durotar");
    assert_eq!(sub, "Razor Hill");
    assert_eq!(
        mini, "Razor Hill",
        "minimap prefers sub-zone when populated"
    );
    assert_eq!(real, "Durotar");
}

#[test]
fn in_instance_real_zone_uses_instance_name() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"A_Admin.SetZone("Stranglethorn Vale", 33)"#)
        .unwrap();
    env.exec(r#"A_Admin.SetInstanceInfo("Deadmines", "party", 1, 5)"#)
        .unwrap();
    let (zone, _sub, _mini, real) = zone_text(&env);
    assert_eq!(zone, "Stranglethorn Vale");
    assert_eq!(
        real, "Deadmines",
        "GetRealZoneText should show the instance name while in_instance",
    );
}

#[test]
fn leaving_instance_restores_zone_as_real() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"A_Admin.SetZone("Durotar", 14)"#).unwrap();
    env.exec(r#"A_Admin.SetInstanceInfo("Ragefire Chasm", "party", 1, 5)"#)
        .unwrap();
    env.exec(r#"A_Admin.SetInInstance(false)"#).unwrap();
    let (_, _, _, real) = zone_text(&env);
    assert_eq!(
        real, "Durotar",
        "after leaving the instance, real zone should fall back to world zone",
    );
}

#[test]
fn clearing_sub_zone_restores_zone_to_minimap() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"A_Admin.SetZone("Durotar", 14)"#).unwrap();
    env.exec(r#"A_Admin.SetSubZone("Razor Hill")"#).unwrap();
    env.exec(r#"A_Admin.SetSubZone("")"#).unwrap();
    let (_, sub, mini, _) = zone_text(&env);
    assert_eq!(sub, "");
    assert_eq!(mini, "Durotar");
}

#[test]
fn zone_text_reflects_live_admin_changes() {
    // Consecutive admin updates should propagate through.
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"A_Admin.SetZone("Zone A", 1)"#).unwrap();
    let (a, _, _, _) = zone_text(&env);
    env.exec(r#"A_Admin.SetZone("Zone B", 2)"#).unwrap();
    let (b, _, _, _) = zone_text(&env);
    assert_eq!(a, "Zone A");
    assert_eq!(b, "Zone B");
}

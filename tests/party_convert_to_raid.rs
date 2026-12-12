#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common::blizzard_addon_harness::with_blizzard_addon_closure;
use wow_ui_sim::client_profile::{self, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::PartyMember;

fn consumer_source() -> &'static str {
    match client_profile::ACTIVE {
        ClientProfile::Retail => "Standard/UnitPopupButtons.lua",
        ClientProfile::WowForever => "Mainline/UnitPopupButtons.lua",
        _ => unreachable!("test is enabled only for Retail and Forever"),
    }
}

fn party_member() -> PartyMember {
    PartyMember {
        raid_subgroup: None,
        map_position: None,
        faction_group: None,
        #[cfg(feature = "client-retail")]
        pvp: None,
        name: "PartyMember".into(),
        name_cached: true,
        connected: true,
        race_index: None,
        class_index: 2,
        level: 60,
        health: 100,
        health_max: 100,
        power: 100,
        power_max: 100,
        power_type: 0,
        power_type_name: "MANA".into(),
        is_leader: false,
        dead_since: None,
        buffs: vec![],
        debuffs: vec![],
    }
}

fn assert_consumer_source(env: &WowLuaEnv, handler: &str) {
    let source: String = env
        .eval(&format!(
            "return debug.getinfo({handler}.OnClick, 'S').source"
        ))
        .unwrap();
    assert!(
        source.contains(consumer_source()),
        "unexpected UnitPopup source: {source}"
    );
}

fn seed_party(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    sim.party_group_active = true;
    sim.party_members = vec![party_member()];
    sim.party_is_raid = Some(false);
}

fn seed_loot_party(env: &WowLuaEnv) {
    seed_party(env);
    env.state().borrow_mut().player.name = "LootPlayer".into();
}

fn assert_master_looter(env: &WowLuaEnv, party: Option<i32>, raid: Option<i32>) {
    let party_lua = party.map_or_else(|| "nil".to_string(), |index| index.to_string());
    let raid_lua = raid.map_or_else(|| "nil".to_string(), |index| index.to_string());
    env.exec(&format!(
        r#"
        local method, partyIndex, raidIndex = C_PartyInfo.GetLootMethod()
        assert(method == 2)
        assert(partyIndex == {party_lua} and raidIndex == {raid_lua})
        local token, legacyParty, legacyRaid = GetLootMethod()
        assert(token == 'master')
        assert(legacyParty == {legacy_party} and legacyRaid == {legacy_raid})
        "#,
        legacy_party = party.unwrap_or(0),
        legacy_raid = raid.unwrap_or(0),
    ))
    .expect("numeric and legacy loot getters should share the selected master looter");
}

fn assert_raid_addon_send(env: &WowLuaEnv, expected: i32) {
    let events_before = env.state().borrow().events.pending().len();
    let records_before = env.state().borrow().message_log.len();
    let senders: &[&str] = match client_profile::ACTIVE {
        ClientProfile::WowForever => &["SendAddonMessage", "SendAddonMessageLogged"],
        _ => &["SendAddonMessage"],
    };
    for name in senders {
        let result: i32 = env
            .eval(&format!(
                "return C_ChatInfo.{name}('RaidProbe', 'raid-data', 'RAID')"
            ))
            .unwrap();
        assert_eq!(result, expected, "{name} RAID send");
    }
    assert_eq!(env.state().borrow().events.pending().len(), events_before);
    let records = env.state().borrow().message_log.len();
    assert_eq!(
        records,
        records_before + usize::from(expected == 0) * senders.len()
    );
}

#[test]
fn original_unit_popup_convert_to_raid_updates_group_readers() {
    let roots = ["Blizzard_FrameXMLUtil", "Blizzard_UnitPopup"];
    with_blizzard_addon_closure(&roots, &[], |env, loaded| {
        assert!(loaded.iter().any(|addon| addon == "Blizzard_UnitPopup"));
        assert_consumer_source(env, "UnitPopupConvertToRaidButtonMixin");
        seed_party(env);
        env.exec(
            r##"
            assert(not IsInRaid())
            assert(select("#", C_PartyInfo.ConvertToRaid()) == 0)
            assert(IsInRaid())
            "##,
        )
        .expect("documented conversion call should update raid state");
        env.state().borrow_mut().party_is_raid = Some(false);
        env.exec(
            r##"
            UnitPopupConvertToRaidButtonMixin:OnClick({})
            assert(IsInRaid() and UnitInRaid("party1"))
            "##,
        )
        .expect("selected Blizzard UnitPopup consumer should convert the active group");
    });
}

#[test]
fn group_conversion_and_confirmed_departure_follow_active_roster() {
    let roots = ["Blizzard_FrameXMLUtil", "Blizzard_UnitPopup"];
    with_blizzard_addon_closure(&roots, &[], |env, _| {
        seed_party(env);
        env.exec(
            r#"
            assert(not IsInRaid())
            C_PartyInfo.ConfirmConvertToRaid()
            assert(IsInRaid())
            UnitPopupConvertToPartyButtonMixin:OnClick({})
            assert(not IsInRaid() and IsInGroup())
        "#,
        )
        .unwrap();
        env.state().borrow_mut().party_members = vec![party_member(); 5];
        env.exec(
            r#"
            C_PartyInfo.ConfirmConvertToRaid()
            UnitPopupConvertToPartyButtonMixin:OnClick({})
            assert(IsInRaid(), 'too many members for a party')
            C_PartyInfo.ConfirmLeaveParty()
            assert(not IsInGroup() and not IsInRaid())
            C_PartyInfo.ConfirmConvertToRaid()
            assert(not IsInRaid(), 'no active group to convert')
        "#,
        )
        .unwrap();
    });
}

#[test]
fn original_unit_popup_master_looter_reports_party_and_raid_indices() {
    let roots = ["Blizzard_FrameXMLUtil", "Blizzard_UnitPopup"];
    with_blizzard_addon_closure(&roots, &[], |env, loaded| {
        assert!(loaded.iter().any(|addon| addon == "Blizzard_UnitPopup"));
        assert_consumer_source(env, "UnitPopupConvertToRaidButtonMixin");
        assert_consumer_source(env, "UnitPopupMasterLooterButtonMixin");
        seed_loot_party(env);
        env.exec("UnitPopupMasterLooterButtonMixin:OnClick({name = 'PartyMember'})")
            .expect("party master-looter selection should succeed");
        assert_master_looter(env, Some(1), None);
        env.exec("UnitPopupConvertToRaidButtonMixin:OnClick({})")
            .expect("original popup should convert the small party to a raid");
        env.exec("UnitPopupMasterLooterButtonMixin:OnClick({name = 'LootPlayer'})")
            .expect("raid master-looter selection for the local player should succeed");
        assert_master_looter(env, None, Some(1));
        env.exec("UnitPopupConvertToPartyButtonMixin:OnClick({})")
            .expect("original popup should convert the small raid back to a party");
        env.exec("UnitPopupMasterLooterButtonMixin:OnClick({name = 'PartyMember'})")
            .expect("party master-looter selection should succeed again");
        assert_master_looter(env, Some(1), None);
    });
}

#[test]
fn original_unit_popup_raid_addon_send_follows_explicit_group_kind() {
    let roots = ["Blizzard_FrameXMLUtil", "Blizzard_UnitPopup"];
    with_blizzard_addon_closure(&roots, &[], |env, loaded| {
        assert!(loaded.iter().any(|addon| addon == "Blizzard_UnitPopup"));
        assert_consumer_source(env, "UnitPopupConvertToRaidButtonMixin");
        seed_party(env);
        env.exec("assert(type(C_ChatInfo.SendAddonMessage) == 'function')")
            .expect("RAID-capable sender is published");
        assert_raid_addon_send(env, 5);
        env.exec("UnitPopupConvertToRaidButtonMixin:OnClick({})")
            .expect("original popup should convert the small party to a raid");
        assert_raid_addon_send(env, 0);
        env.exec("UnitPopupConvertToPartyButtonMixin:OnClick({})")
            .expect("original popup should convert the small raid back to a party");
        assert_raid_addon_send(env, 5);
        env.state().borrow_mut().party_members = vec![party_member(); 6];
        assert_raid_addon_send(env, 5);
    });
}

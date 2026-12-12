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

fn assert_consumer_source(env: &WowLuaEnv) {
    let source: String = env
        .eval("return debug.getinfo(UnitPopupConvertToRaidButtonMixin.OnClick, 'S').source")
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

#[test]
fn original_unit_popup_convert_to_raid_updates_group_readers() {
    let roots = ["Blizzard_FrameXMLUtil", "Blizzard_UnitPopup"];
    with_blizzard_addon_closure(&roots, &[], |env, loaded| {
        assert!(loaded.iter().any(|addon| addon == "Blizzard_UnitPopup"));
        assert_consumer_source(env);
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

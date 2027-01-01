//! The followers of the player. Contract: `docs/specs/garrison-state.md`.
#![cfg(feature = "retail-12-1-5")]

use wow_ui_sim::lua_api::WowLuaEnv;

/// Index 1 of the race table is the Orc; follower 34 is then Olin Umberhide.
fn horde_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().player.race_index = 1;
    env
}

#[test]
fn a_catalogue_follower_has_the_side_of_the_player() {
    let env = horde_env();
    env.exec(
        r##"
        local G = C_Garrison
        assert(G.GetFollowerNameByID(34) == "Olin Umberhide")
        assert(G.GetFollowerTypeByID(34) == 1)
        local info = G.GetFollowerInfo(34)
        assert(info.followerID == 34 and info.level == 90 and info.quality == 2)
        assert(info.isCollected == nil and info.iLevel == 600)
        assert(select("#", G.GetFollowerNameByID(99999999)) == 0)
        assert(G.IsFollowerCollected(34) == false)
    "##,
    )
    .unwrap();
    env.state().borrow_mut().player.race_index = 0;
    let name: String = env
        .eval("return C_Garrison.GetFollowerNameByID(34)")
        .unwrap();
    assert_eq!(name, "Qiana Moonshadow");
}

#[test]
fn an_owned_follower_has_an_id_text_and_its_own_values() {
    let env = horde_env();
    env.exec(
        r#"
        local G, added = C_Garrison, {}
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("GARRISON_FOLLOWER_ADDED")
        frame:SetScript("OnEvent", function(_, _, ...) added = {...} end)
        local id = A_Admin.AddGarrisonFollower(34, [[{"level":95,"xp":7,"abilityIDs":[104]}]])
        assert(id == "0x0000000000000001" and added[1] == id and added[4] == 95)

        local list = G.GetFollowers(1)
        assert(#list == 1 and list[1].followerID == id and list[1].garrFollowerID == 34)
        assert(list[1].isCollected and list[1].levelXP == 3000 and list[1].status == nil)
        assert(G.GetNumFollowers(1) == 1 and G.GetNumActiveFollowers(1) == 1)
        assert(G.GetFollowerXP(id) == 7 and G.GetFollowerLevel(id) == 95)
        assert(G.IsFollowerCollected(34))

        local ability = G.GetFollowerAbilities(id)[1]
        assert(ability.name == "Sap" and ability.isTrait == false)
        assert(ability.counters[9].name == "Deadly Minions" and ability.counters[9].factor == 300)
        assert(G.GetFollowerAbilityCounterMechanicInfo(104) == 9)
        assert(G.GetNumFollowersForMechanic(1, 9) == 1)

        G.RenameFollower(id, "Olin the Second")
        assert(G.GetFollowerName(id) == "Olin the Second")
        G.RenameFollower(id, "")
        assert(G.GetFollowerName(id) == "Olin Umberhide")
        assert(not pcall(G.GetFollowerName, "0x0000000000000009"))
    "#,
    )
    .unwrap();
}

#[test]
fn putting_a_follower_aside_is_free_and_taking_it_back_costs_gold() {
    let env = horde_env();
    let cost: i64 = env
        .eval("return C_Garrison.GetFollowerActivationCost()")
        .unwrap();
    env.state().borrow_mut().player.money = cost + 1;
    env.exec(
        r#"
        local G = C_Garrison
        local id = A_Admin.AddGarrisonFollower(34)
        assert(G.GetNumFollowerActivationsRemaining(2) == 1)
        G.SetFollowerInactive(id, true)
        assert(G.GetFollowerStatus(id) == GARRISON_FOLLOWER_INACTIVE)
        assert(G.GetNumActiveFollowers(1) == 0)
        G.SetFollowerInactive(id, false)
        assert(G.GetFollowerStatus(id) == nil and GetMoney() == 1)
        assert(G.GetNumFollowerActivationsRemaining(2) == 0)
        G.SetFollowerInactive(id, true)
        G.SetFollowerInactive(id, false)
        assert(G.GetFollowerStatus(id) == GARRISON_FOLLOWER_INACTIVE)
        G.RemoveFollower(id)
        assert(G.GetNumFollowers(1) == 0)
    "#,
    )
    .unwrap();
}

/// The stock counters of the follower tab: one button for each of the nine threats of the first garrison, sorted by name
/// from the right to the left, and the fourteen of the ships.
#[test]
fn the_threat_counters_show_the_threats_of_the_follower_type() {
    let env = crate::common::panel_fixtures::started_panel_env();
    env.exec(
        r##"
        C_AddOns.LoadAddOn('Blizzard_GarrisonTemplates')
        local threats = GarrisonThreatCountersFrame.ThreatsList
        assert(#threats == 9, #threats)
        assert(threats[1].name == 'Wild Aggression' and threats[9].name == 'Danger Zones')
        assert(threats[1].id == 1 and threats[1].Icon:GetTexture() == 136080)
        local ships = C_Garrison.GetAllEncounterThreats(Enum.GarrisonFollowerType.FollowerType_6_0_Boat)
        assert(#ships == 14 and ships[1].factor > 0)
        assert(#C_Garrison.GetAllEncounterThreats(99) == 0)
        local ok, message = pcall(C_Garrison.GetAllEncounterThreats)
        assert(not ok and message:find('Usage: C_Garrison.GetAllEncounterThreats(followerType)', 1, true))
    "##,
    )
    .unwrap();
}

#![cfg(feature = "client-wowforever")]
//! Forever `C_Garrison.IsAtGarrisonMissionNPC` reads `A_Admin.SetAtGarrisonMissionNPC`.
//! Its original callers (Blizzard_BFAMissionUI.lua:232, Blizzard_CovenantMissionUI.lua:280)
//! are in Blizzard_GarrisonUI, which Forever excludes (`## ExcludeLoadGameType:
//! camelot`), so the test calls the API.

#[test]
fn forever_mission_npc_query_follows_the_supplied_interaction() {
    crate::common::with_timeout(120, || {
        let env = crate::common::forever_game_env();
        let states: (bool, bool, bool) = env
            .eval(
                r#"
                A_Admin.SetAtGarrisonMissionNPC(true)
                local at = C_Garrison.IsAtGarrisonMissionNPC()
                A_Admin.SetAtGarrisonMissionNPC(false)
                local away = C_Garrison.IsAtGarrisonMissionNPC()
                A_Admin.SetAtGarrisonMissionNPC(true)
                return at, away, C_Garrison.IsAtGarrisonMissionNPC()
                "#,
            )
            .expect("the mission NPC query reads the supplied state");
        assert_eq!(states, (true, false, true));
    });
}

/// Forever 70707 has no garrison rows and this player has no garrison: the reads that Retail
/// shares give the answers of an absent garrison. Contract: `docs/specs/garrison-state.md`.
#[test]
fn forever_garrison_reads_answer_without_a_garrison() {
    crate::common::with_timeout(120, || {
        let env = crate::common::forever_game_env();
        env.exec(
            r#"
            local G = C_Garrison
            for name, list in pairs({
                buildings = G.GetBuildings(2), plots = G.GetPlots(1), forBuilding = G.GetPlotsForBuilding(8),
                sizes = G.GetBuildingsForSize(2, 1), followers = G.GetFollowers(1),
                experience = G.GetFollowerXPTable(1), effects = G.GetMissionBonusAbilityEffects(1),
            }) do assert(type(list) == "table" and next(list) == nil, name) end
            for _, name in ipairs({"HasShipyard", "IsUsingPartyGarrison", "IsVisitGarrisonAvailable", "ShouldShowMapTab"}) do
                assert(G[name](1) == false, name)
            end
            assert(G.IsPlayerInGarrison(2) == false and G.CanUpgradeGarrison(1) == false)
            assert(select('#', G.GetGarrisonInfo(2)) == 0 and G.GetNumFollowers(1) == 0)
            assert(G.GetMissionName(1) == nil and G.GetMissionDeploymentInfo(1) == nil)
            assert(G.GetCombatLogSpellInfo(4) == nil and G.GetCompleteTalent(111) == 0)
            "#,
        )
        .expect("the garrison reads answer without a garrison");
    });
}

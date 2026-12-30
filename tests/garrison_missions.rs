//! Garrison missions with a party. Contract: `docs/specs/garrison-state.md`.
#![cfg(feature = "retail-12-1-5")]

use wow_ui_sim::lua_api::WowLuaEnv;

/// Mission 3 "Landfall Recovery": level 90, one follower, 5 Garrison Resources, 30 minutes, a base
/// chance of 65, and one enemy with mechanic 9 "Deadly Minions" of factor 300.
const PRELUDE: &str = r##"
    G = C_Garrison
    A_Admin.SetGarrisonMissions({{
        missionID = 3, name = "Landfall Recovery", followerTypeID = 1, maxFollowers = 1,
        missionDBID = 171, level = 90, durationSeconds = 1800, duration = "30 min",
        timeLeft = "30 min", xp = 100, canBeCompleted = true, inProgress = false,
        completed = false, rewards = {{currencyID = 0, quantity = 250}, {itemID = 6948, quantity = 1}},
    }})
    seen = {}
    local listener = CreateFrame("Frame")
    for _, event in ipairs({"GARRISON_MISSION_STARTED", "GARRISON_MISSION_COMPLETE_RESPONSE",
        "GARRISON_MISSION_BONUS_ROLL_COMPLETE", "GARRISON_FOLLOWER_XP_CHANGED"}) do
        listener:RegisterEvent(event)
    end
    listener:SetScript("OnEvent", function(_, event, ...)
        local parts = {event}
        for i = 1, select("#", ...) do
            local value = select(i, ...)
            parts[i + 1] = type(value) == "table" and "{}" or tostring(value)
        end
        seen[#seen + 1] = table.concat(parts, " ")
    end)
    function take_seen()
        local text = table.concat(seen, "\n")
        seen = {}
        return text
    end
"##;

const RESOURCES: i32 = 824;

fn mission_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.player.race_index = 1;
        sim.currency_info.get_mut(&RESOURCES).unwrap().quantity = 100;
    }
    env.exec(PRELUDE).unwrap();
    env
}

fn resources(env: &WowLuaEnv) -> i32 {
    env.state().borrow().currency_info[&RESOURCES].quantity
}

#[test]
fn the_row_of_a_mission_adds_its_details() {
    let env = mission_env();
    env.exec(
        r##"
        local info = G.GetBasicMissionInfo(3)
        assert(info.missionID == 3 and info.name == "Landfall Recovery" and info.xp == 100)
        assert(info.cost == 5 and info.costCurrencyTypesID == 824 and info.numFollowers == 1)
        assert(info.isMaxLevel == false and info.canStart and #info.followers == 0)
        assert(info.missionEndTime == nil and info.requiredChampions == nil)
        assert(G.GetAvailableMissions(1)[1].cost == 5)

        local deployment = G.GetMissionDeploymentInfo(3)
        assert(deployment.environment == "Snow" and deployment.xp == 100)
        local enemy = deployment.enemies[1]
        assert(#deployment.enemies == 1 and enemy.name == "Bladespire Raider")
        assert(enemy.mechanics[1].mechanicTypeID == 9 and enemy.mechanics[1].factor == 300)

        assert(G.GetMissionLink(3) ==
            "|cffffff00|Hgarrmission:3:00000000000000ab|h[Landfall Recovery]|h|r")
        assert(select("#", G.GetBasicMissionInfo(4)) == 0 and select("#", G.GetMissionLink(4)) == 0)
        assert(G.GetMissionSuccessChance(4) == 0 and select("#", G.GetPartyMissionInfo(4)) == 0)
    "##,
    )
    .unwrap();
}

/// 65 + 35 * (what the followers bring / 400): 100 for the follower and 300 for the counter.
#[test]
fn a_counter_and_the_level_decide_the_chance() {
    let env = mission_env();
    env.exec(
        r#"
        assert(G.GetMissionSuccessChance(3) == 65)
        assert(G.GetMissionUncounteredMechanics(3)[1][1] == 9)

        local plain = A_Admin.AddGarrisonFollower(34, [[{"abilityIDs":[]}]])
        assert(G.AddFollowerToMission(3, plain))
        assert(G.GetMissionSuccessChance(3) == 74)
        assert(G.GetFollowerStatus(plain) == GARRISON_FOLLOWER_IN_PARTY)

        local countering = A_Admin.AddGarrisonFollower(153, [[{"abilityIDs":[104]}]])
        assert(G.AddFollowerToMission(3, countering) == false)
        G.RemoveFollowerFromMission(3, plain)
        assert(G.GetFollowerStatus(plain) == nil and G.GetNumFollowersOnMission(3) == 0)
        assert(G.AddFollowerToMission(3, countering))
        assert(G.GetMissionSuccessChance(3) == 100 and #G.GetMissionUncounteredMechanics(3)[1] == 0)
        assert(G.IsMechanicFullyCountered(3, countering, 9, 104))
        assert(G.GetFollowerBiasForMission(3, countering) == 0)

        local text, seconds, improved, chance, buffs, effects, xp, currencies, gold =
            G.GetPartyMissionInfo(3)
        assert(text == "30 min" and seconds == 1800 and not improved and chance == 100)
        assert(#buffs == 0 and effects.hasKillTroopsEffect == false and xp == 0)
        assert(next(currencies) == nil and gold == 1)

        local rows = G.GetBuffedFollowersForMission(3, false)
        assert(rows[plain] == nil and rows[countering][1].counterID == 9)
        assert(rows[countering][1].name == "Sap")
        assert(G.GetMissionDisplayIDs(3)[1][1].id > 0)

        local low = A_Admin.AddGarrisonFollower(34, [[{"level":88}]])
        assert(math.abs(G.GetFollowerBiasForMission(3, low) + 2 / 3) < 0.001)
        assert(G.GetFollowerUnderBiasReason(3, low) == 2)
    "#,
    )
    .unwrap();
}

#[test]
fn a_mission_is_paid_runs_and_gives_its_rewards_once() {
    let env = mission_env();
    let money = env.state().borrow().player.money;
    env.exec(
        r#"
        G.StartMission(3)
        assert(take_seen() == "" and #G.GetInProgressMissions(1) == 0)
        id = A_Admin.AddGarrisonFollower(34, [[{"abilityIDs":[104]}]])
        G.AddFollowerToMission(3, id)
        G.StartMission(3)
        assert(take_seen() == "GARRISON_MISSION_STARTED 1 3")
        local info = G.GetInProgressMissions(1)[1]
        assert(info.followers[1] == id and info.missionEndTime and info.timeLeftSeconds > 1700)
        assert(#G.GetCompleteMissions(1) == 0 and G.CanOpenMissionChest(3) == false)
        assert(G.GetFollowerMissionTimeLeftSeconds(id) > 1700)
        G.RemoveFollowerFromMission(3, id)
        assert(G.GetNumFollowersOnMission(3) == 1)

        G.MarkMissionComplete(3)
        assert(take_seen() == "GARRISON_MISSION_COMPLETE_RESPONSE 3 false false false {} nil")
    "#,
    )
    .unwrap();
    assert_eq!(resources(&env), 95);

    {
        let mut sim = env.state().borrow_mut();
        sim.garrison_mission_lists.missions[0].started_at = Some(0);
    }
    env.exec(
        r#"
        local items = C_Item.GetItemCount(6948)
        assert(#G.GetCompleteMissions(1) == 1 and G.IsFollowerOnCompletedMission(id))
        G.MarkMissionComplete(3)
        assert(take_seen() == "GARRISON_MISSION_COMPLETE_RESPONSE 3 true true false {} nil")
        assert(G.CanOpenMissionChest(3))
        G.MissionBonusRoll(3)
        assert(take_seen() == "GARRISON_FOLLOWER_XP_CHANGED 1 " .. id .. " 100 0 90 2\n"
            .. "GARRISON_MISSION_BONUS_ROLL_COMPLETE 3 true")
        assert(C_Item.GetItemCount(6948) == items + 1)
        assert(G.GetFollowerXP(id) == 100 and G.GetFollowerStatus(id) == nil)
        G.MissionBonusRoll(3)
        assert(take_seen() == "" and #G.GetCompleteMissions(1) == 0)
    "#,
    )
    .unwrap();
    assert_eq!(env.state().borrow().player.money, money + 250);
}

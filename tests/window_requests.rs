//! Requests of the group, guild, PvP and chat windows, and the answers of the server (answer 537).

use crate::common::event_log;
use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    event_log::install(&env);
    env.exec("A_Admin.SetManualClock(100)").unwrap();
    env
}

#[test]
fn a_finder_group_has_restrictions_until_it_ends() {
    let env = env();
    let restricted = || env.eval::<bool>("return HasLFGRestrictions()").unwrap();
    assert!(!restricted());
    env.state().borrow_mut().is_party_lfg = true;
    assert!(restricted());
    env.exec(if cfg!(modern_retail_api) {
        "C_PartyInfo.LeaveParty()"
    } else {
        "LeaveParty()"
    })
    .unwrap();
    assert!(!restricted());
}

#[test]
fn a_player_with_the_inactive_aura_is_inactive() {
    let env = env();
    env.exec("assert(PlayerIsPVPInactive('player') == false)")
        .unwrap();
    let mut aura = env.state().borrow().player.buffs[0].clone();
    aura.spell_id = 43681;
    env.state().borrow_mut().player.buffs.push(aura);
    env.exec(
        "assert(PlayerIsPVPInactive('player') == true)
         assert(PlayerIsPVPInactive('party4') == false)",
    )
    .unwrap();
}

/// The owner of a channel can change its password. The zone channels have no moderator.
#[test]
fn the_server_answers_a_channel_password() {
    let env = env();
    env.exec(
        r#"
        JoinPermanentChannel("Anvils")
        local id = GetChannelName("Anvils")
        assert(id > 0, "joined")
        passwordNotices = {}
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("CHAT_MSG_CHANNEL_NOTICE")
        watcher:RegisterEvent("CHAT_MSG_CHANNEL_NOTICE_USER")
        watcher:SetScript("OnEvent", function(_, event, reason, _, _, _, _, _, _, index, name)
            local kind = event:match("_USER$") and "user " or ""
            table.insert(passwordNotices, kind .. reason .. " " .. index .. " " .. name)
        end)
        SetChannelPassword("Anvils", "secret")
        SetChannelPassword(id, "")
        SetChannelPassword(id .. ". Anvils", 12)
        SetChannelPassword("Elsewhere", "secret")
        SetChannelPassword(99, "secret")
        SetChannelPassword("", "secret")
        assert(#passwordNotices == 0, "no answer in the call")
        passwordId = id
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.exec(
        r#"
        local changed = "user PASSWORD_CHANGED " .. passwordId .. " Anvils"
        local expected = table.concat({ changed, changed, changed, "NOT_MEMBER 0 Elsewhere" }, ", ")
        local actual = table.concat(passwordNotices, ", ")
        assert(actual == expected, actual)
        assert(not pcall(SetChannelPassword, "Anvils"))
        "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn each_pvp_request_has_its_own_limit() {
    let env = env();
    env.exec(
        r#"
        for _ = 1, 7 do
            assert(select('#', RequestRatedInfo()) == 0)
        end
        RequestPVPRewards()
        RequestRandomBattlegroundInstanceInfo()
        "#,
    )
    .unwrap();
    for (event, count) in [
        ("PVP_RATED_STATS_UPDATE", 5),
        ("PVP_REWARDS_UPDATE", 1),
        ("PVPQUEUE_ANYWHERE_SHOW", 1),
    ] {
        assert_eq!(event_log::count_after_pass(&env, event), count, "{event}");
    }
    env.exec("A_Admin.AdvanceTime(1.5) RequestRatedInfo()")
        .unwrap();
    assert_eq!(
        event_log::count_after_pass(&env, "PVP_RATED_STATS_UPDATE"),
        5
    );
    env.exec("A_Admin.AdvanceTime(0.5) RequestRatedInfo()")
        .unwrap();
    assert_eq!(
        event_log::count_after_pass(&env, "PVP_RATED_STATS_UPDATE"),
        6
    );
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_pvp_options_are_five_booleans() {
    let env = env();
    env.exec(
        r#"
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("PVP_TYPES_ENABLED")
        watcher:SetScript("OnEvent", function(_, _, ...) pvpTypes = { n = select('#', ...), ... } end)
        RequestPVPOptionsEnabled()
        assert(pvpTypes == nil, "no answer in the call")
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.exec(
        r#"
        assert(pvpTypes.n == 5)
        for index = 1, 5 do assert(type(pvpTypes[index]) == "boolean", index) end
        "#,
    )
    .unwrap();
}

/// Three of four players are in the guild. This is a guild group only inside an instance.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn each_guild_party_answer_sends_the_state() {
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        sim.party_members.truncate(3);
        sim.party_group_active = true;
        sim.world.instance_max_players = 5;
        let names: Vec<String> = (sim.party_members.iter())
            .map(|member| member.name.clone())
            .collect();
        assert_eq!(names.len(), 3, "the default party");
        let mut mate = sim.world.guild_members[0].clone();
        sim.world.guild_members.clear();
        for name in &names[..2] {
            mate.name = name.clone();
            sim.world.guild_members.push(mate.clone());
        }
    }
    env.exec(
        r#"
        guildStates = {}
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("GUILD_PARTY_STATE_UPDATED")
        watcher:SetScript("OnEvent", function(_, _, state) table.insert(guildStates, tostring(state)) end)
        RequestGuildPartyState()
        RequestGuildPartyState()
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.state().borrow_mut().world.in_instance = true;
    env.exec("RequestGuildPartyState()").unwrap();
    env.process_timers().unwrap();
    env.exec(
        r#"
        local actual = table.concat(guildStates, " ")
        assert(actual == "false false true", actual)
        local inGroup, present, required = InGuildParty()
        assert(inGroup == true and present == 3 and required == 3, present .. " " .. required)
        "#,
    )
    .unwrap();
}

/// Bits 1 to 3 of `ChrClasses.RolesMask`. No value for a unit that does not exist.
#[test]
fn a_unit_has_the_roles_of_its_class() {
    let env = env();
    for table in [
        include_str!("../data/blizzard/db2/era-1.15.9.70003/ChrClasses.csv"),
        include_str!("../data/blizzard/db2/mists-5.5.4.70268/ChrClasses.csv"),
        include_str!("../data/blizzard/db2/wowforever-1.60.1.70707/ChrClasses.csv"),
        include_str!("../data/blizzard/db2/retail-12.1.5.70783/ChrClasses.csv"),
    ] {
        let mut rows = table.lines().map(|row| row.split(',').collect::<Vec<_>>());
        let header = rows.next().unwrap();
        let column = |name: &str| header.iter().position(|field| *field == name).unwrap();
        for row in rows {
            // The text columns with a comma are in front of the ID, so count from the end.
            let number = |name| {
                row[row.len() - header.len() + column(name)]
                    .parse::<i32>()
                    .unwrap()
            };
            let (class, mask) = (number("ID"), number("RolesMask"));
            let expected = [2, 4, 8].map(|bit| mask & bit != 0);
            let roles: (bool, bool, bool) = env
                .eval(&format!(
                    "A_Admin.SetPlayerClass({class}); return UnitGetAvailableRoles('player')"
                ))
                .unwrap();
            assert_eq!([roles.0, roles.1, roles.2], expected, "class {class}");
        }
    }
    env.exec(
        "A_Admin.SetPlayerClass(8)
         local tank, healer, damage = UnitGetAvailableRoles('player')
         assert(tank == false and healer == false and damage == true)
         assert(select('#', UnitGetAvailableRoles('party9')) == 0)",
    )
    .unwrap();
}

/// The roles come from the class: a druid of level 5 without a specialization has all three.
#[test]
fn a_hybrid_without_a_specialization_has_all_roles_of_its_class() {
    let env = env();
    env.exec("A_Admin.SetPlayerClass(11) A_Admin.SetPlayerLevel(5)")
        .unwrap();
    env.state().borrow_mut().player.active_spec_index = 0;
    for query in [
        "UnitGetAvailableRoles('player')",
        "C_LFGList.GetAvailableRoles()",
    ] {
        let roles: (bool, bool, bool) = env.eval(&format!("return {query}")).unwrap();
        assert_eq!(roles, (true, true, true), "{query}");
    }
}

/// The stock dungeon finder enables the role buttons of the class.
#[cfg(feature = "client-wrath")]
#[test]
fn the_dungeon_finder_of_wrath_lets_a_priest_heal() {
    let env = crate::common::panel_fixtures::setup_env();
    env.exec(
        r#"
        A_Admin.SetPlayerClass(5)
        ShowUIPanel(LFDParentFrame)
        LFG_UpdateRolesChangeable()
        assert(not LFDQueueFrameRoleButtonTank:IsEnabled() or LFDQueueFrameRoleButtonTank:IsEnabled() == 0)
        LFDQueueFrameRoleButtonHealer.checkButton:Click()
        local _, _, healer = GetLFGRoles()
        assert(healer)
        "#,
    )
    .unwrap();
}

/// With rule 93 on another value than 2, a mage cannot be the healer of the group.
#[cfg(feature = "client-wowforever")]
#[test]
fn a_role_that_the_class_does_not_have_is_refused() {
    let env = env();
    env.exec(
        "A_Admin.SetPlayerClass(8)
         assert(UnitSetRole('player', 'HEALER') == true)
         A_Admin.SetGameRule('PremadeGroupFinderStyle', 1)
         assert(UnitSetRole('player', 'TANK') == false)
         assert(UnitGroupRolesAssigned('player') == 'HEALER')
         assert(UnitSetRole('player', 'DAMAGER') == true)
         assert(UnitSetRole('player', 'NONE') == true)",
    )
    .unwrap();
}

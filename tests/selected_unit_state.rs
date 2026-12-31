//! `target` and `focus` name the unit itself: its values have one place.

use crate::common::event_log;
use crate::common::player_cast::{HEAL_SPELL, cast_to_the_end};
use wow_ui_sim::lua_api::WowLuaEnv;

/// A group of the player and three members, and helpers for both selections.
fn group_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create environment");
    env.exec(
        r#"
        A_Admin.SetManualClock(100)
        A_Admin.SetPartySize(3)
        A_Admin.SetPlayerHealth(900, 1000)
        for index = 1, 3 do A_Admin.SetPartyMemberHealth(index, 50000, 100000) end
        uninvite = UninviteUnit or C_PartyInfo.UninviteUnit
        function selectBoth(unit)
            TargetUnit(unit)
            FocusUnit(unit)
        end
        function assertHealth(expected, maximum, ...)
            for _, unit in ipairs({...}) do
                assert(UnitHealth(unit) == expected, unit .. ' health ' .. UnitHealth(unit))
                assert(UnitHealthMax(unit) == maximum, unit .. ' maximum ' .. UnitHealthMax(unit))
            end
        end
        "#,
    )
    .expect("form the group");
    env
}

fn run(env: &WowLuaEnv, script: &str) {
    env.exec(script)
        .unwrap_or_else(|error| panic!("{error}\n{script}"));
}

fn health_events(env: &WowLuaEnv) -> Vec<String> {
    let mut events = event_log::take(env);
    events.retain(|event| event.starts_with("UNIT_HEALTH|"));
    events
}

#[test]
fn a_changed_member_is_the_changed_target_and_focus() {
    let env = group_env();
    run(&env, "selectBoth('party2')");
    event_log::install(&env);
    run(
        &env,
        "A_Admin.SetPartyMemberHealth(2, 1234, 80000) \
         assertHealth(1234, 80000, 'party2', 'target', 'focus')",
    );
    assert_eq!(
        health_events(&env),
        [
            "UNIT_HEALTH|party2",
            "UNIT_HEALTH|target",
            "UNIT_HEALTH|focus"
        ]
    );
    run(
        &env,
        "A_Admin.SetPartyMemberHealth(1, 1, 80000) assertHealth(1234, 80000, 'target', 'focus')",
    );
    assert_eq!(health_events(&env), ["UNIT_HEALTH|party1"]);
}

#[test]
fn a_raid_member_has_events_for_its_raid_token() {
    let env = group_env();
    env.state().borrow_mut().party_is_raid = Some(true);
    run(&env, "TargetUnit('party2')");
    event_log::install(&env);
    run(&env, "A_Admin.SetPartyMemberHealth(2, 1234, 80000)");
    let member = [
        "UNIT_HEALTH|party2",
        "UNIT_HEALTH|raid3",
        "UNIT_HEALTH|target",
    ];
    assert_eq!(health_events(&env), member);
    run(&env, "A_Admin.SetPlayerHealth(800, 1000)");
    let player = ["UNIT_HEALTH|player", "UNIT_HEALTH|raid1"];
    assert_eq!(health_events(&env), player);
}

#[test]
fn a_changed_selection_is_the_changed_member() {
    let env = group_env();
    run(
        &env,
        r#"
        selectBoth('party1')
        A_Admin.SetTargetHealth(77, 7000)
        assertHealth(77, 7000, 'party1', 'target', 'focus')
        A_Admin.SetFocusHealth(88, 8000)
        assertHealth(88, 8000, 'party1', 'target', 'focus')
        A_Admin.SetTargetPower(5, 60)
        A_Admin.SetFocusPower(6, 60)
        for _, unit in ipairs({'party1', 'target', 'focus'}) do
            assert(UnitPower(unit) == 6 and UnitPowerMax(unit) == 60, unit)
        end
        assertHealth(50000, 100000, 'party2')
        "#,
    );
}

#[test]
fn a_dead_member_is_a_dead_target_and_focus() {
    let env = group_env();
    run(
        &env,
        r#"
        selectBoth('party3')
        local function check(dead)
            for _, unit in ipairs({'party3', 'target', 'focus'}) do
                assert(UnitIsDead(unit) == dead, unit)
                assert(UnitIsDeadOrGhost(unit) == dead, unit)
                local option = SecureCmdOptionParse('[@' .. unit .. ',dead] dead; alive')
                assert(option == (dead and 'dead' or 'alive'), unit .. ' ' .. option)
            end
        end
        check(false)
        A_Admin.KillPartyMember(3)
        check(true)
        A_Admin.ResPartyMember(3)
        check(false)
        A_Admin.SetPartyMemberHealth(3, 0, 100000)
        check(true)
        "#,
    );
}

#[test]
fn the_player_as_target_and_focus_has_the_values_of_the_player() {
    let env = group_env();
    run(&env, "selectBoth('player')");
    event_log::install(&env);
    run(
        &env,
        "A_Admin.SetPlayerHealth(300, 1000) assertHealth(300, 1000, 'player', 'target', 'focus')",
    );
    assert_eq!(
        health_events(&env),
        [
            "UNIT_HEALTH|player",
            "UNIT_HEALTH|target",
            "UNIT_HEALTH|focus"
        ]
    );
    run(
        &env,
        r#"
        A_Admin.SetTargetHealth(0, 1000)
        assertHealth(0, 1000, 'player', 'target', 'focus')
        assert(UnitIsDead('player') and UnitIsDead('target') and UnitIsDead('focus'))
        assert(SecureCmdOptionParse('[@player,dead] dead; alive') == 'dead')
        A_Admin.SetFocusPower(11, 200)
        assert(UnitPower('player') == 11 and UnitPowerMax('target') == 200)
        "#,
    );
}

#[test]
fn a_completed_heal_reaches_the_targeted_member() {
    let env = group_env();
    run(&env, "selectBoth('party2')");
    event_log::install(&env);
    cast_to_the_end(&env, HEAL_SPELL, None);
    run(
        &env,
        r#"
        assertHealth(70000, 100000, 'party2', 'target', 'focus')
        assertHealth(50000, 100000, 'party1')
        assertHealth(900, 1000, 'player')
        "#,
    );
    assert_eq!(
        health_events(&env),
        [
            "UNIT_HEALTH|party2",
            "UNIT_HEALTH|target",
            "UNIT_HEALTH|focus"
        ]
    );
}

#[test]
fn a_selected_member_that_leaves_stays_selected_with_its_last_values() {
    let env = group_env();
    run(
        &env,
        r#"
        selectBoth('party1')
        local name, guid = UnitName('party1'), UnitGUID('party1')
        A_Admin.SetPartyMemberHealth(1, 4321, 90000)
        uninvite(name)
        for _, unit in ipairs({'target', 'focus'}) do
            assert(UnitName(unit) == name and UnitGUID(unit) == guid, unit)
            assert(not UnitInParty(unit), unit)
        end
        assertHealth(4321, 90000, 'target', 'focus')
        A_Admin.SetPartyMemberHealth(1, 9, 90000)
        assertHealth(4321, 90000, 'target', 'focus')
        A_Admin.SetTargetHealth(10, 90000)
        assertHealth(9, 90000, 'party1')
        "#,
    );
}

#[test]
fn a_selected_member_stays_the_same_person_when_an_earlier_one_leaves() {
    let env = group_env();
    run(
        &env,
        r#"
        selectBoth('party2')
        local name = UnitName('party2')
        uninvite(UnitName('party1'))
        assert(UnitName('party1') == name and UnitIsUnit('target', 'party1'))
        A_Admin.SetPartyMemberHealth(1, 55, 100000)
        assertHealth(55, 100000, 'target', 'focus')
        "#,
    );
}

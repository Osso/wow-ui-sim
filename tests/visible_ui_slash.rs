#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/visible_ui_17.rs"]
mod selected_game_ui;

fn run_slash_case(input: &str, commands: &str) {
    let env = selected_game_ui::startup();
    env.exec(input).unwrap();
    submit_slash_commands(&env, commands);
}

fn submit_slash_commands(env: &wow_ui_sim::lua_api::WowLuaEnv, commands: &str) {
    env.exec("assert(C_AddOns.IsAddOnLoaded('Blizzard_ChatFrameBase'))")
        .unwrap();
    env.exec(&format!(
        "{}\n{}",
        include_str!("fixtures/visible_ui_slash.lua"),
        commands
    ))
    .unwrap();
}

#[test]
fn original_chatlist_lists_joined_and_named_channels() {
    run_slash_case("", include_str!("fixtures/visible_ui_chatlist.lua"));
}

#[test]
fn original_afk_toggles_outside_a_rated_deserter_match() {
    run_slash_case("", include_str!("fixtures/visible_ui_afk.lua"));
}

#[test]
fn original_startattack_addresses_both_requested_enemies() {
    let env = selected_game_ui::startup();
    env.exec("A_Admin.SetEnemyPool({name='Audit Ogre', level=20}, {name='Audit Gnoll', level=22}); TargetUnit('player')").unwrap();
    for (token, expected) in [("enemy1", "Audit Ogre"), ("enemy2", "Audit Gnoll")] {
        let commands = format!(
            "local requestedUnit = {token:?}\n{}",
            include_str!("fixtures/visible_ui_startattack.lua")
        );
        submit_slash_commands(&env, &commands);
        let state = env.state().borrow();
        let recipient = state.casting.as_ref().unwrap().target.as_ref().unwrap();
        assert_eq!(recipient.name, expected);
        drop(state);
        submit_slash_commands(
            &env,
            "StopAttack(); assert(not UnitCastingInfo('player'), 'attack reset did not clear the marker')",
        );
    }
    submit_slash_commands(
        &env,
        "submit('/startattack player'); assert(not UnitCastingInfo('player'))",
    );
}

/// The Forever tables have no Holy Light (82326), so it is instant there. Redemption has a time.
/// It costs 400 mana there, more than the test player has by default, and needs a dead friend.
#[test]
fn original_cast_submits_two_named_spells() {
    // Holy Light is a spell of another specialization: the player learns it.
    let (second_spell, learn) = if cfg!(feature = "client-wowforever") {
        (
            "Redemption",
            "A_Admin.SetPartySize(1) A_Admin.KillPartyMember(1)",
        )
    } else {
        ("Holy Light", "A_Admin.LearnSpell(82326)")
    };
    run_slash_case(
        &format!(
            "A_Admin.SetPlayerClass(2) A_Admin.SetPlayerPower(10000, 10000, 0) secondSpell = '{second_spell}' {learn}"
        ),
        include_str!("fixtures/visible_ui_cast.lua"),
    );
}

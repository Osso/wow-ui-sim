//! The stock DEATH window of Wrath (`FrameXML/StaticPopup.lua:1125`).
#![cfg(feature = "client-wrath")]

use rilua::Val;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{BattlefieldQueue, BattlefieldStatus};
use wow_ui_sim::screen::ScreenKind;

const DIE: &str = r#"
A_Admin.SetManualClock(100)
A_Admin.SetPlayerHealth(0, 650)
A_Admin.SetReleaseTimeRemaining(360)
A_Admin.FireEvent("PLAYER_DEAD")
A_Admin.AdvanceTime(.2)
"#;

fn started_game() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env.state().borrow_mut().lua_errors.clear();
    env
}

fn die_then(env: &WowLuaEnv, check: &str) {
    env.exec(DIE).expect("player death");
    env.exec(check).expect("death window");
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}

#[test]
fn a_release_turns_the_dead_player_into_a_ghost() {
    WowLuaEnv::new()
        .expect("Lua environment")
        .exec(
            r#"
            A_Admin.SetPlayerHealth(0, 650)
            A_Admin.SetReleaseTimeRemaining(-1)
            assert(GetReleaseTimeRemaining() == -1 and UnitIsDead("player"))
            RepopMe()
            assert(UnitIsGhost("player") and not UnitIsDead("player"))
            assert(GetReleaseTimeRemaining() == 0)
            "#,
        )
        .expect("release");
}

#[test]
fn the_death_window_releases_the_spirit() {
    die_then(
        &started_game(),
        r#"
        local dialog = _G[assert(StaticPopup_Visible("DEATH"), "the death must open the window")]
        assert(not dialog.button2:IsShown(), "no option to come back")
        assert(dialog.button1:GetText() == DEATH_RELEASE and dialog.button1:IsEnabled())
        dialog.button1:Click()
        assert(UnitIsGhost("player") and not StaticPopup_Visible("DEATH"))
        "#,
    );
}

#[test]
fn the_death_window_offers_the_first_usable_option() {
    let env = started_game();
    env.exec(
        r#"
        A_Admin.AddSelfResurrectOption("Reincarnation", 1, 20608, false, true, 1)
        assert(HasSoulstone() == nil, "an option without use gives no text")
        A_Admin.AddSelfResurrectOption("Use Soulstone", 1, 20707, true, true, 2)
        "#,
    )
    .expect("options");
    die_then(
        &env,
        r#"
        local dialog = _G[assert(StaticPopup_Visible("DEATH"))]
        assert(dialog.button2:IsShown() and dialog.button2:IsEnabled())
        assert(dialog.button2:GetText() == "Use Soulstone")
        A_Admin.SetResurrectionBlocked(true)
        dialog.button2:Click()
        assert(UnitIsDead("player") and StaticPopup_Visible("DEATH"), "blocked")
        A_Admin.SetResurrectionBlocked(false)
        dialog.button2:Click()
        assert(UnitHealth("player") == 650 and not UnitIsDead("player"))
        assert(not StaticPopup_Visible("DEATH"))
        assert(HasSoulstone() == nil, "a limited option works once")
        "#,
    );
}

#[test]
fn the_battleground_offer_hides_the_death_window() {
    let env = started_game();
    die_then(&env, r#"assert(StaticPopup_Visible("DEATH"))"#);
    {
        let mut sim = env.state().borrow_mut();
        let deadline = sim.clock_elapsed() + std::time::Duration::from_secs(80);
        sim.supply_battlefield_queue(BattlefieldQueue {
            status: BattlefieldStatus::Confirm,
            index: 1,
            name: "Warsong Gulch".into(),
            expiration_deadline: Some(deadline),
            ..Default::default()
        });
    }
    env.fire_event_with_args("UPDATE_BATTLEFIELD_STATUS", &[Val::Num(1.0)])
        .expect("queue event");
    env.exec(
        r#"
        local offer = _G[assert(StaticPopup_Visible("CONFIRM_BATTLEFIELD_ENTRY"))]
        assert(StaticPopup_Visible("DEATH"), "both windows are open")
        offer.button1:Click()
        assert(GetBattlefieldStatus(1) == "active")
        assert(not StaticPopup_Visible("DEATH"), "the request must report success")
        "#,
    )
    .expect("battleground offer");
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}

#[test]
fn the_death_window_offers_the_spectator_mode_in_an_arena() {
    let env = started_game();
    env.exec(
        r#"
        A_Admin.SetBattlefieldArena(true, false)
        A_Admin.SetManualClock(100)
        A_Admin.SetPlayerHealth(0, 650)
        A_Admin.SetReleaseTimeRemaining(-1)
        A_Admin.FireEvent("PLAYER_DEAD")
        A_Admin.AdvanceTime(.2)
        local dialog = _G[assert(StaticPopup_Visible("DEATH"))]
        assert(dialog.text:GetText() == DEATH_RELEASE_SPECTATOR, dialog.text:GetText())
        "#,
    )
    .expect("arena death window");
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}

#[test]
fn a_ghost_comes_back_at_the_spirit_healer() {
    let env = started_game();
    env.exec(include_str!("fixtures/wrath_spirit_healer.lua"))
        .expect("spirit healer windows");
    env.process_timers().expect("deliver queued events");
    env.exec(r#"assert(UnghostCount == 3, "each revival ends the ghost form")"#)
        .expect("revival events");
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}

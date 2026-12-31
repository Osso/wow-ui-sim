//! Integration tests for `src/lua_api/globals/offer_verbs.rs`.

use wow_ui_sim::lua_api::WowLuaEnv;

use crate::common::event_log;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    event_log::install(&env);
    env
}

// ── AcceptDuel / CancelDuel ───────────────────────────────────────────────────

#[test]
fn accept_duel_consumes_offer_and_fires_duel_finished() {
    let env = env();
    env.state().borrow_mut().pending_duel = Some("Arthas".into());
    env.exec("AcceptDuel()").unwrap();
    assert!(env.state().borrow().pending_duel.is_none());
    assert_eq!(event_log::count_after_pass(&env, "DUEL_FINISHED"), 1);
}

#[test]
fn accept_duel_without_offer_is_silent() {
    let env = env();
    assert!(env.state().borrow().pending_duel.is_none());
    env.exec("AcceptDuel()").unwrap();
    assert_eq!(event_log::count_after_pass(&env, "DUEL_FINISHED"), 0);
}

/// The Decline button of the duel popup calls `CancelDuel`.
#[cfg(not(modern_retail_api))]
#[test]
fn decline_duel_consumes_offer_and_fires_duel_finished() {
    let env = env();
    env.state().borrow_mut().pending_duel = Some("Arthas".into());
    env.exec("CancelDuel()").unwrap();
    assert!(env.state().borrow().pending_duel.is_none());
    assert_eq!(event_log::count_after_pass(&env, "DUEL_FINISHED"), 1);
}

// ── AcceptResurrect / DeclineResurrect ────────────────────────────────────────

#[test]
fn accept_resurrect_clears_dead_since_and_fires_player_alive() {
    let env = env();
    {
        let mut st = env.state().borrow_mut();
        st.pending_resurrect = Some("Tyrande".into());
        st.player.health = 0;
    }
    env.exec("AcceptResurrect()").unwrap();
    let st = env.state().borrow();
    assert!(st.pending_resurrect.is_none());
    assert_eq!(st.player.health, st.player.health_max);
    drop(st);
    assert_eq!(event_log::count_after_pass(&env, "PLAYER_ALIVE"), 1);
}

/// The "Leave" row of the queue menu.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn hearth_and_resurrect_needs_the_offer_and_a_hearthstone() {
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        sim.pending_resurrect = Some("Tyrande".into());
        sim.player.health = 0;
        sim.has_hearthstone = false;
    }
    env.exec("assert(not CanHearthAndResurrectFromArea()); HearthAndResurrectFromArea()")
        .unwrap();
    assert_eq!(env.state().borrow().player.health, 0);
    env.state().borrow_mut().has_hearthstone = true;
    env.exec("assert(CanHearthAndResurrectFromArea()); HearthAndResurrectFromArea()")
        .unwrap();
    let sim = env.state().borrow();
    assert!(sim.pending_resurrect.is_none() && sim.player.health == sim.player.health_max);
}

#[test]
fn decline_resurrect_clears_offer_silently() {
    let env = env();
    env.state().borrow_mut().pending_resurrect = Some("Tyrande".into());
    env.exec("DeclineResurrect()").unwrap();
    assert!(env.state().borrow().pending_resurrect.is_none());
    assert_eq!(event_log::count_after_pass(&env, "PLAYER_ALIVE"), 0);
}

// ── RetrieveCorpse ────────────────────────────────────────────────────────────

#[test]
fn retrieve_corpse_revives_player_and_fires_events() {
    let env = env();
    {
        let mut st = env.state().borrow_mut();
        st.corpse_available = true;
        st.player.health = 0;
    }
    env.exec("RetrieveCorpse()").unwrap();
    let st = env.state().borrow();
    assert!(!st.corpse_available);
    assert_eq!(st.player.health, st.player.health_max);
    drop(st);
    assert_eq!(event_log::count_after_pass(&env, "PLAYER_ALIVE"), 1);
    assert_eq!(event_log::count_after_pass(&env, "CORPSE_OUT_OF_RANGE"), 1);
    assert_eq!(event_log::count_after_pass(&env, "CORPSE_IN_RANGE"), 0);
}

#[test]
fn retrieve_corpse_without_corpse_is_noop() {
    let env = env();
    env.exec("RetrieveCorpse()").unwrap();
    assert_eq!(event_log::count_after_pass(&env, "PLAYER_ALIVE"), 0);
}

// ── ResurrectGetOfferer ───────────────────────────────────────────────────────

#[test]
fn resurrect_get_offerer_returns_pending_name() {
    let env = env();
    env.state().borrow_mut().pending_resurrect = Some("Malfurion".into());
    let name: String = env.eval("return ResurrectGetOfferer()").unwrap();
    assert_eq!(name, "Malfurion");
}

#[test]
fn resurrect_get_offerer_returns_nil_when_no_offer() {
    let env = env();
    let is_nil: bool = env.eval("return ResurrectGetOfferer() == nil").unwrap();
    assert!(is_nil);
}

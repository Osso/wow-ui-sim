//! Integration tests for `src/lua_api/globals/battlefield_verbs.rs`.

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::BattlefieldStatus;

#[cfg(feature = "client-wrath")]
use crate::common::event_log;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

fn watch_queue_status(env: &WowLuaEnv) {
    env.exec(
        r#"
        QueueUpdates=0
        local listener=CreateFrame('Frame')
        listener:RegisterEvent('UPDATE_BATTLEFIELD_STATUS')
        listener:SetScript('OnEvent',function(_,_,index)
            QueueUpdates=QueueUpdates+1
            LastQueueIndex=index
        end)
    "#,
    )
    .unwrap();
}

// ── JoinBattlefield ───────────────────────────────────────────────────────────

#[test]
fn join_battlefield_queues_player_and_fires_status() {
    let env = env();
    watch_queue_status(&env);
    env.exec("C_PvP.JoinBattlefield(3)").unwrap();
    let st = env.state().borrow();
    assert_eq!(st.battlefield_queue.status, BattlefieldStatus::Queued);
    assert_eq!(st.battlefield_queue.index, 1);
    assert!(st.battlefield_queue.name.contains('3'));
    drop(st);
    assert_eq!(env.eval::<i32>("return QueueUpdates").unwrap(), 1);
    assert_eq!(env.eval::<i32>("return LastQueueIndex").unwrap(), 1);
}

#[test]
fn join_battlefield_defaults_index_to_one() {
    let env = env();
    env.exec("C_PvP.JoinBattlefield()").unwrap();
    assert_eq!(env.state().borrow().battlefield_queue.index, 1);
}

/// Wrath has no `GetMaxBattlefieldID`.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_highest_slot_id_rises_with_a_queue_and_stays_after_it() {
    env()
        .exec(
            r#"
        assert(GetMaxBattlefieldID() == 0, "no queue slot was given out")
        C_PvP.JoinBattlefield(3)
        assert(GetMaxBattlefieldID() == 1, "a new queue takes the lowest free slot")
        assert(GetBattlefieldStatus(1) == "queued" and GetBattlefieldStatus(3) == "none")
        LeaveBattlefield()
        assert(GetMaxBattlefieldID() == 1, "the end of a queue does not lower the maximum")
        assert(GetBattlefieldStatus(1) == "none")
    "#,
        )
        .unwrap();
}

// ── AcceptBattlefieldPort ─────────────────────────────────────────────────────

#[test]
fn accept_battlefield_port_true_activates_queue() {
    let env = env();
    env.exec("C_PvP.JoinBattlefield(2)").unwrap();
    env.exec("assert(AcceptBattlefieldPort(1, 1) == true)")
        .unwrap();
    let st = env.state().borrow();
    assert_eq!(st.battlefield_queue.status, BattlefieldStatus::Active);
}

#[test]
fn accept_battlefield_port_false_clears_queue() {
    let env = env();
    env.exec("C_PvP.JoinBattlefield(2)").unwrap();
    env.exec("assert(AcceptBattlefieldPort(1, false) == true)")
        .unwrap();
    let st = env.state().borrow();
    assert_eq!(st.battlefield_queue.status, BattlefieldStatus::None);
    assert_eq!(st.battlefield_queue.index, 0);
    assert!(st.battlefield_queue.name.is_empty());
}

#[test]
fn accept_battlefield_port_of_a_slot_without_a_queue_changes_nothing() {
    let env = env();
    env.exec("assert(AcceptBattlefieldPort(1, true) == false)")
        .unwrap();
    assert_eq!(
        env.state().borrow().battlefield_queue.status,
        BattlefieldStatus::None
    );
    env.exec(
        r#"
        C_PvP.JoinBattlefield(1)
        local updates = 0
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("UPDATE_BATTLEFIELD_STATUS")
        listener:SetScript("OnEvent", function() updates = updates + 1 end)
        assert(AcceptBattlefieldPort(2, true) == false)
        assert(AcceptBattlefieldPort(2, false) == false)
        assert(updates == 0 and GetBattlefieldStatus(1) == "queued")
        "#,
    )
    .unwrap();
}

/// Clean-room answer 255: the time to enter ends the offer, but not the right to decline it.
#[test]
fn accept_battlefield_port_after_the_offer_ended_only_declines() {
    let env = env();
    env.exec("C_PvP.JoinBattlefield(2)").unwrap();
    {
        let mut sim = env.state().borrow_mut();
        let now = sim.clock_elapsed();
        sim.battlefield_queue.status = BattlefieldStatus::Confirm;
        sim.battlefield_queue.expiration_deadline = Some(now);
    }
    env.exec("assert(AcceptBattlefieldPort(1, true) == false)")
        .unwrap();
    assert_eq!(
        env.state().borrow().battlefield_queue.status,
        BattlefieldStatus::Confirm
    );
    env.exec("assert(AcceptBattlefieldPort(1, false) == true)")
        .unwrap();
}

#[test]
fn accept_battlefield_port_needs_a_number() {
    env()
        .exec(
            r#"
            local ok, message = pcall(AcceptBattlefieldPort, nil, true)
            assert(not ok and message:find("Usage: AcceptBattlefieldPort(id, accept)", 1, true))
            "#,
        )
        .unwrap();
}

// ── LeaveBattlefield ──────────────────────────────────────────────────────────

#[test]
fn leave_battlefield_clears_and_fires_status() {
    let env = env();
    watch_queue_status(&env);
    env.exec(
        "C_PvP.JoinBattlefield(5)
               LeaveBattlefield()",
    )
    .unwrap();
    let st = env.state().borrow();
    assert_eq!(st.battlefield_queue.status, BattlefieldStatus::None);
    assert_eq!(st.battlefield_queue.index, 0);
    drop(st);
    assert_eq!(env.eval::<i32>("return QueueUpdates").unwrap(), 2);
    assert_eq!(env.eval::<i32>("return LastQueueIndex").unwrap(), 1);
}

/// The third value is the instance on Classic and the team size on Mainline; both are 0.
/// The suspend flag is the ninth value on Classic and the fifth one on Mainline; Wrath
/// has no such value.
const EMPTY_SLOT: &str = r#"
    local values = { GetBattlefieldStatus(1) }
    local suspended = SUSPENDED_POSITION and values[SUSPENDED_POSITION] or false
    assert(values[1] == "none" and values[2] == EMPTY_NAME and values[3] == 0 and suspended == false,
        "the slot must be empty")
"#;

#[test]
fn every_way_out_of_a_suspended_queue_empties_the_slot() {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    let position = match ACTIVE {
        ClientProfile::Wrath => "nil",
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary => "9",
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => "5",
    };
    let name = if ACTIVE.shares_retail_12_api() {
        "''"
    } else {
        "nil"
    };
    let env = env();
    env.exec(&format!(
        "SUSPENDED_POSITION = {position}; EMPTY_NAME = {name}"
    ))
    .unwrap();
    let host_input = if ACTIVE.shares_retail_12_api() {
        "A_Admin.SetBattlefieldQueue(1, false)"
    } else {
        "LeaveBattlefield()"
    };
    for way_out in [
        "LeaveBattlefield()",
        "AcceptBattlefieldPort(1, false)",
        host_input,
    ] {
        suspend_queue_for_instance(&env, 12);
        env.exec(way_out).unwrap();
        env.exec(EMPTY_SLOT)
            .unwrap_or_else(|error| panic!("{way_out}: {error}"));
    }

    suspend_queue_for_instance(&env, 12);
    env.state().borrow_mut().battlefield_queue.status = BattlefieldStatus::None;
    env.exec(EMPTY_SLOT).expect("host input of the status only");
}

fn suspend_queue_for_instance(env: &WowLuaEnv, instance_id: i32) {
    env.exec("C_PvP.JoinBattlefield(1)").unwrap();
    let mut sim = env.state().borrow_mut();
    assert_eq!(sim.battlefield_queue.status, BattlefieldStatus::Queued);
    sim.battlefield_queue.suspended = true;
    sim.battlefield_queue.instance_id = instance_id;
}

// ── QueueForLFG ───────────────────────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn queue_for_lfg_sets_queued_status_with_lfg_name() {
    let env = env();
    env.exec("QueueForLFG(789)").unwrap();
    let st = env.state().borrow();
    assert_eq!(st.battlefield_queue.status, BattlefieldStatus::Queued);
    assert!(st.battlefield_queue.name.contains("LFG Dungeon 789"));
}

// ── RequestBattlefieldPositions ───────────────────────────────────────────────

#[cfg(feature = "client-wrath")]
#[test]
fn request_battlefield_positions_fires_no_score_event() {
    let env = env();
    event_log::install(&env);
    env.exec("RequestBattlefieldPositions()").unwrap();
    assert_eq!(
        event_log::count_after_pass(&env, "UPDATE_BATTLEFIELD_SCORE"),
        0
    );
}

// ── BattlefieldStatus as_wow_str ──────────────────────────────────────────────

#[test]
fn battlefield_status_strings_match_retail_tokens() {
    assert_eq!(BattlefieldStatus::None.as_wow_str(), "none");
    assert_eq!(BattlefieldStatus::Queued.as_wow_str(), "queued");
    assert_eq!(BattlefieldStatus::Confirm.as_wow_str(), "confirm");
    assert_eq!(BattlefieldStatus::Active.as_wow_str(), "active");
}

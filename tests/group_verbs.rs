//! Integration tests for `src/lua_api/globals/group_verbs.rs`.

use wow_ui_sim::lua_api::WowLuaEnv;

use crate::common::event_log;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    event_log::install(&env);
    env
}

/// Wrath reports a roster change with its own two events.
fn roster_changed(env: &WowLuaEnv) -> bool {
    let count = |name| event_log::count_after_pass(env, name);
    if cfg!(feature = "client-wrath") {
        count("PARTY_MEMBERS_CHANGED") == 1
            && count("RAID_ROSTER_UPDATE") == 1
            && count("GROUP_ROSTER_UPDATE") == 0
    } else {
        count("GROUP_ROSTER_UPDATE") > 0
    }
}

// ── InviteToGroup ─────────────────────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn invite_to_group_appends_member_and_flags_active() {
    let env = env();
    let before = env.state().borrow().party_members.len();
    env.exec(r#"InviteToGroup("Arthas")"#).unwrap();
    let st = env.state().borrow();
    assert_eq!(st.party_members.len(), before + 1);
    assert_eq!(
        st.party_members.last().map(|m| m.name.clone()),
        Some("Arthas".to_string())
    );
    assert!(st.party_group_active);
    drop(st);
    assert!(roster_changed(&env));
}

#[test]
#[cfg(not(modern_retail_api))]
fn invite_to_group_empty_name_is_noop() {
    let env = env();
    let before = env.state().borrow().party_members.len();
    env.exec(r#"InviteToGroup("")"#).unwrap();
    assert_eq!(env.state().borrow().party_members.len(), before);
}

// ── AcceptGroup / DeclineGroup ────────────────────────────────────────────────

#[test]
fn accept_group_flags_active_and_fires_roster() {
    let env = env();
    env.state().borrow_mut().party_group_active = false;
    env.exec("AcceptGroup()").unwrap();
    assert!(env.state().borrow().party_group_active);
    assert!(roster_changed(&env));
}

#[test]
fn decline_group_sends_no_event() {
    let env = env();
    env.exec("DeclineGroup()").unwrap();
    env.process_timers().unwrap();
    assert!(
        event_log::take(&env).is_empty(),
        "DeclineGroup must not send events"
    );
}

#[test]
fn the_invitation_dialog_joins_the_group_or_ends_the_offer() {
    let env = crate::common::panel_fixtures::started_panel_env();
    env.exec(
        r#"
        local function dialog() return (select(2, StaticPopup_Visible("PARTY_INVITE"))) end
        local function button(index)
            local shown = assert(dialog(), "the invitation opens the dialog")
            A_Admin.AdvanceTime(0.6) -- The modern dialog unlocks its decline button after half a second.
            local getter = shown["GetButton"..index]
            return getter and getter(shown) or _G[shown:GetName().."Button"..index]
        end
        A_Admin.SetManualClock(100)
        A_Admin.SetPartySize(0)
        A_Admin.SetPartyInvite("Thrynn")
        button(2):Click()
        assert(not dialog() and not UnitExists("party1"))
        AcceptGroup()
        assert(not UnitExists("party1"), "the declined offer is at an end")
        A_Admin.SetPartySize(0)
        A_Admin.SetPartyInvite("Thrynn")
        A_Admin.SetPartyInvite(nil)
        assert(not dialog(), "the inviter takes the offer back")
        A_Admin.SetPartyInvite("Thrynn")
        button(1):Click()
        assert(not dialog() and UnitName("party1") == "Thrynn")
        local isLeader = UnitIsGroupLeader or UnitIsPartyLeader
        assert(isLeader("party1") and not isLeader("player"))
        "#,
    )
    .unwrap();
}

// ── LeaveParty ────────────────────────────────────────────────────────────────

#[test]
fn leave_party_clears_roster_and_fires_event() {
    let env = env();
    // Default party has members — confirm they disappear.
    let had_members = !env.state().borrow().party_members.is_empty();
    {
        let mut st = env.state().borrow_mut();
        st.party_leader_index = Some(0);
        st.is_party_lfg = true;
        st.everyone_assistant = true;
        #[cfg(feature = "retail-12-0-7")]
        {
            st.party_assistants.insert("Ada-Realm".into());
            let player_name = st.player.name.clone();
            st.party_assistant_exclusions.insert(player_name);
        }
    }
    env.exec(if cfg!(modern_retail_api) {
        "C_PartyInfo.LeaveParty()"
    } else {
        "LeaveParty()"
    })
    .unwrap();
    let st = env.state().borrow();
    assert!(st.party_members.is_empty());
    assert!(!st.party_group_active);
    assert_eq!(st.party_leader_index, None);
    assert!(!st.is_party_lfg);
    assert!(!st.everyone_assistant);
    #[cfg(feature = "retail-12-0-7")]
    {
        assert!(st.party_assistants.is_empty());
        assert!(st.party_assistant_exclusions.is_empty());
    }
    drop(st);
    if had_members {
        assert!(roster_changed(&env));
    }
}

// ── RemoveFromParty ───────────────────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn remove_from_party_by_name_succeeds() {
    let env = env();
    let first_name = env
        .state()
        .borrow()
        .party_members
        .first()
        .map(|m| m.name.clone())
        .expect("default party should exist");
    let before = env.state().borrow().party_members.len();
    env.exec(&format!(r#"RemoveFromParty("{first_name}")"#))
        .unwrap();
    let st = env.state().borrow();
    assert_eq!(st.party_members.len(), before - 1);
    assert!(st.party_members.iter().all(|m| m.name != first_name));
    drop(st);
    assert!(roster_changed(&env));
}

#[test]
#[cfg(not(modern_retail_api))]
fn remove_from_party_unknown_name_is_noop() {
    let env = env();
    let before = env.state().borrow().party_members.len();
    env.exec(r#"RemoveFromParty("NobodyHere")"#).unwrap();
    assert_eq!(env.state().borrow().party_members.len(), before);
}

#[test]
fn a_member_keeps_its_guid_when_another_member_leaves() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetPartySize(3)
        local name, guid = UnitName("party2"), UnitGUID("party2")
        local uninvite = UninviteUnit or C_PartyInfo.UninviteUnit
        uninvite(UnitName("party1"))
        assert(UnitName("party1") == name and UnitGUID("party1") == guid)
        assert(UnitTokenFromGUID == nil or UnitTokenFromGUID(guid) == "party1")
        A_Admin.SetPartySize(3)
        assert(UnitGUID("party3") ~= UnitGUID("party1") and UnitGUID("party3") ~= UnitGUID("party2"))
        "#,
    )
    .unwrap();
}

// ── UninviteUnit / KickUnit ───────────────────────────────────────────────────

#[test]
fn uninvite_unit_by_party_token_removes_indexed_member() {
    let env = env();
    let first_name = env.state().borrow().party_members[0].name.clone();
    env.state().borrow_mut().party_group_active = true;
    #[cfg(not(feature = "retail-12-0-7"))]
    env.exec(r#"UninviteUnit("party1")"#).unwrap();
    #[cfg(feature = "retail-12-0-7")]
    env.exec(r#"assert(rawget(_G, "UninviteUnit") == nil); C_PartyInfo.UninviteUnit("party1")"#)
        .unwrap();
    assert!(
        env.state()
            .borrow()
            .party_members
            .iter()
            .all(|m| m.name != first_name)
    );
}

#[test]
fn uninvite_unit_by_name_removes_matching_member() {
    let env = env();
    let second_name = env.state().borrow().party_members[1].name.clone();
    env.state().borrow_mut().party_group_active = true;
    #[cfg(not(feature = "retail-12-0-7"))]
    env.exec(&format!(r#"UninviteUnit("{second_name}")"#))
        .unwrap();
    #[cfg(feature = "retail-12-0-7")]
    env.exec(&format!(
        r#"assert(rawget(_G, "UninviteUnit") == nil); C_PartyInfo.UninviteUnit("{second_name}")"#
    ))
    .unwrap();
    assert!(
        env.state()
            .borrow()
            .party_members
            .iter()
            .all(|m| m.name != second_name)
    );
}

#[test]
#[cfg(not(modern_retail_api))]
fn kick_unit_aliases_uninvite_unit() {
    let env = env();
    let name = env.state().borrow().party_members[0].name.clone();
    env.state().borrow_mut().party_group_active = true;
    env.exec(r#"KickUnit("party1")"#).unwrap();
    assert!(
        env.state()
            .borrow()
            .party_members
            .iter()
            .all(|m| m.name != name)
    );
}

// ── ReadyCheck ────────────────────────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn ready_check_fires_event() {
    let env = env();
    let delivered: bool = env
        .eval(
            r#"
            local frame = CreateFrame("Frame")
            local event
            frame:RegisterEvent("READY_CHECK")
            frame:SetScript("OnEvent", function(_, firedEvent)
                event = firedEvent
            end)
            ReadyCheck()
            return event == "READY_CHECK"
            "#,
        )
        .unwrap();

    assert!(
        delivered,
        "ReadyCheck should synchronously deliver READY_CHECK"
    );
}

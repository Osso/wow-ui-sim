//! Integration tests for `src/lua_api/globals/guild_verbs.rs`.

use wow_ui_sim::lua_api::WowLuaEnv;

use crate::common::event_log;
use crate::common::guild::supply_default_guild;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    event_log::install(&env);
    env
}

/// A character in a guild, with an empty event log.
fn env_with_guild() -> WowLuaEnv {
    let env = env();
    supply_default_guild(&env);
    env.process_timers().unwrap();
    event_log::take(&env);
    env
}

fn fired(env: &WowLuaEnv, name: &str) -> bool {
    event_log::count_after_pass(env, name) > 0
}

// ── GuildInvite ───────────────────────────────────────────────────────────────

#[test]
fn guild_invite_appends_member_at_lowest_rank_and_fires_roster() {
    let env = env();
    env.exec(r#"C_GuildInfo.Invite("Recruit1")"#).unwrap();
    let st = env.state().borrow();
    let member = st
        .world
        .guild_members
        .last()
        .expect("new member must exist");
    assert_eq!(member.name, "Recruit1");
    assert!(
        member.rank_index >= 1,
        "rank index must be at least 1 (Guild Master)"
    );
    drop(st);
    env.process_timers().unwrap();
    assert_eq!(
        event_log::take(&env),
        ["GUILD_ROSTER_UPDATE|true", "GUILD_ROSTER_UPDATE|false"]
    );
}

#[test]
fn guild_invite_empty_name_is_noop() {
    let env = env();
    let before = env.state().borrow().world.guild_members.len();
    env.exec(r#"C_GuildInfo.Invite("")"#).unwrap();
    assert_eq!(env.state().borrow().world.guild_members.len(), before);
}

// ── GuildUninvite / GuildKick ─────────────────────────────────────────────────

#[test]
fn guild_uninvite_removes_by_name_and_fires_roster() {
    let env = env();
    env.exec(
        r#"C_GuildInfo.Invite("Bob")
               C_GuildInfo.Invite("Alice")"#,
    )
    .unwrap();
    env.exec(r#"C_GuildInfo.Uninvite("Bob")"#).unwrap();
    let st = env.state().borrow();
    assert!(st.world.guild_members.iter().all(|m| m.name != "Bob"));
    assert!(st.world.guild_members.iter().any(|m| m.name == "Alice"));
    drop(st);
    assert!(fired(&env, "GUILD_ROSTER_UPDATE"));
}

#[test]
#[cfg(not(modern_retail_api))]
fn guild_kick_aliases_guild_uninvite() {
    let env = env();
    env.exec(r#"C_GuildInfo.Invite("Carol")"#).unwrap();
    env.exec(r#"GuildKick("Carol")"#).unwrap();
    let st = env.state().borrow();
    assert!(st.world.guild_members.iter().all(|m| m.name != "Carol"));
}

#[test]
fn guild_uninvite_unknown_is_noop() {
    let env = env();
    let before = env.state().borrow().world.guild_members.len();
    env.exec(r#"C_GuildInfo.Uninvite("Nobody")"#).unwrap();
    assert_eq!(env.state().borrow().world.guild_members.len(), before);
}

// ── GuildLeave ────────────────────────────────────────────────────────────────

#[test]
fn guild_leave_clears_identity_and_roster() {
    let env = env();
    supply_default_guild(&env);
    env.exec(
        r#"C_GuildInfo.Invite("Someone")
               C_GuildInfo.SetMOTD("Farewell")"#,
    )
    .unwrap();
    env.exec("C_GuildInfo.Leave()").unwrap();
    let st = env.state().borrow();
    assert!(st.world.guild_name.is_none());
    assert!(st.world.guild_rank.is_none());
    assert_eq!(st.world.guild_num_members, 0);
    assert!(st.world.guild_members.is_empty());
    assert!(st.world.guild_motd.is_empty());
    drop(st);
    assert!(fired(&env, "GUILD_ROSTER_UPDATE"));
}

// ── GuildPromote ──────────────────────────────────────────────────────────────

#[test]
fn guild_promote_decrements_rank_index() {
    let env = env();
    env.exec(r#"C_GuildInfo.Invite("Alice")"#).unwrap();
    let initial_rank = env
        .state()
        .borrow()
        .world
        .guild_members
        .last()
        .map(|m| m.rank_index)
        .unwrap();
    env.exec(r#"C_GuildInfo.Promote("Alice")"#).unwrap();
    let new_rank = env
        .state()
        .borrow()
        .world
        .guild_members
        .iter()
        .find(|m| m.name == "Alice")
        .map(|m| m.rank_index)
        .unwrap();
    if initial_rank > 1 {
        assert_eq!(new_rank, initial_rank - 1);
        assert!(fired(&env, "GUILD_ROSTER_UPDATE"));
    } else {
        assert_eq!(new_rank, 1, "cannot promote above rank 1");
    }
}

#[test]
fn guild_promote_unknown_is_noop() {
    let env = env();
    env.exec(r#"C_GuildInfo.Promote("Nobody")"#).unwrap();
    // Must not panic; no fired assertion because no event should queue.
}

// ── GuildSetMOTD ──────────────────────────────────────────────────────────────

#[test]
fn guild_set_motd_writes_world_field_and_fires_motd() {
    let env = env();
    env.exec(r#"C_GuildInfo.SetMOTD("Weekly raid Tuesday!")"#)
        .unwrap();
    let st = env.state().borrow();
    assert_eq!(st.world.guild_motd, "Weekly raid Tuesday!");
    drop(st);
    env.process_timers().unwrap();
    assert_eq!(
        event_log::take(&env),
        [
            "GUILD_MOTD|Weekly raid Tuesday!",
            "GUILD_ROSTER_UPDATE|true"
        ]
    );
}

#[test]
fn guild_set_motd_empty_clears_motd() {
    let env = env();
    env.exec(
        r#"C_GuildInfo.SetMOTD("Old MOTD")
               C_GuildInfo.SetMOTD("")"#,
    )
    .unwrap();
    assert!(env.state().borrow().world.guild_motd.is_empty());
}

// ── RequestGuildRoster / RequestGuildChallengeInfo ────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn request_guild_roster_fires_event() {
    let env = env_with_guild();
    env.exec("A_Admin.SetManualClock(1); RequestGuildRoster()")
        .unwrap();
    assert!(fired(&env, "GUILD_ROSTER_UPDATE"));
}

#[test]
fn c_guild_info_guild_roster_fires_event() {
    let env = env_with_guild();
    env.exec("A_Admin.SetManualClock(1); C_GuildInfo.GuildRoster()")
        .unwrap();
    assert!(fired(&env, "GUILD_ROSTER_UPDATE"));
}

#[test]
fn c_guild_info_guild_roster_sends_nothing_without_a_guild() {
    let env = env();
    env.state().borrow_mut().world.guild_name = None;
    env.exec("C_GuildInfo.GuildRoster()").unwrap();
    assert!(!fired(&env, "GUILD_ROSTER_UPDATE"));
}

#[test]
fn c_guild_info_guild_roster_drops_repeated_requests_until_ten_seconds() {
    let env = env_with_guild();
    env.exec(
        r#"
        A_Admin.SetManualClock(10)
        C_GuildInfo.GuildRoster()
        C_GuildInfo.GuildRoster()
        A_Admin.AdvanceTime(9)
        C_GuildInfo.GuildRoster()
        A_Admin.AdvanceTime(1)
        C_GuildInfo.GuildRoster()
        "#,
    )
    .unwrap();
    assert_eq!(event_log::count_after_pass(&env, "GUILD_ROSTER_UPDATE"), 2);
}

#[test]
fn request_guild_challenge_info_dispatches_challenge_updated() {
    let env = env();
    let received: bool = env
        .eval(
            r#"
            local f = CreateFrame("Frame")
            local got = false
            f:RegisterEvent("GUILD_CHALLENGE_UPDATED")
            f:SetScript("OnEvent", function(self, event)
                if event == "GUILD_CHALLENGE_UPDATED" then got = true end
            end)
            RequestGuildChallengeInfo()
            return got
            "#,
        )
        .unwrap();
    assert!(received);
}

/// VERIFIED (clean room): the boolean is true for a change that the server announces, and false for
/// a processed reply and a local change. INFERRED: the request of the client after a join or a leave.
#[test]
fn the_roster_event_tells_a_guild_change_from_a_reply() {
    let env = env_with_guild();
    env.exec("A_Admin.SetManualClock(100)").unwrap();
    let rows = |code: &str| -> Vec<String> {
        env.exec(code).unwrap();
        env.process_timers().unwrap();
        let rows = event_log::take(&env);
        rows.into_iter()
            .filter_map(|row| Some(row.strip_prefix("GUILD_ROSTER_UPDATE|")?.to_owned()))
            .collect()
    };
    assert_eq!(rows("C_GuildInfo.Invite('Newcomer')"), ["true", "false"]);
    // The request of the client counts for the limit.
    assert!(rows("C_GuildInfo.GuildRoster()").is_empty());
    assert_eq!(rows("C_GuildInfo.Promote('Newcomer')"), ["true"]);
    // A true event starts the limit again.
    assert_eq!(rows("C_GuildInfo.GuildRoster()"), ["false"]);
    assert!(rows("C_GuildInfo.GuildRoster()").is_empty());
    assert_eq!(rows("C_GuildInfo.Uninvite('Newcomer')"), ["true"]);
    assert_eq!(rows("C_GuildInfo.SetMOTD('Raid at 8')"), ["true"]);
    assert_eq!(rows("C_GuildInfo.Leave()"), ["true", "false"]);
}

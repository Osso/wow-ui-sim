//! `C_GuildInfo.GetClubId` / `IsGuildOfficer` / `CanSpeakInGuildChat`.
//!
//! NOTE: `tests/guild_info.rs` is a separate aspirational test for seeded
//! MOTD / InfoText, which are unimplemented and were failing before this
//! PLAN item. This file scopes to the three probes actually in the PLAN.

#[cfg(not(modern_retail_api))]
use crate::common::guild::supply_default_guild;
use wow_ui_sim::lua_api::WowLuaEnv;

/// Only the Classic clients of the simulator have `GetClubId`.
fn probes(env: &WowLuaEnv) -> (Option<String>, bool, bool) {
    env.eval(
        r#"
        return C_GuildInfo.GetClubId and C_GuildInfo.GetClubId(),
               C_GuildInfo.IsGuildOfficer(),
               C_GuildInfo.CanSpeakInGuildChat()
        "#,
    )
    .unwrap()
}

#[test]
fn defaults_not_officer_can_speak() {
    let env = WowLuaEnv::new().unwrap();
    let (_, officer, can_speak) = probes(&env);
    assert!(!officer);
    assert!(can_speak, "chat default is true (no mute)");
}

#[test]
#[cfg(not(modern_retail_api))]
fn admin_sets_club_id() {
    let env = WowLuaEnv::new().unwrap();
    supply_default_guild(&env);
    env.exec(r#"A_Admin.SetGuildClubId("42-alliance-heroes")"#)
        .unwrap();
    let (club, _, _) = probes(&env);
    assert_eq!(club.as_deref(), Some("42-alliance-heroes"));
}

#[test]
#[cfg(not(modern_retail_api))]
fn admin_clears_club_id_on_nil_or_empty() {
    let env = WowLuaEnv::new().unwrap();
    supply_default_guild(&env);
    let scenario = probes(&env).0;
    assert_eq!(scenario.as_deref(), Some("guild-0"));
    for cleared in ["''", "nil"] {
        env.exec(r#"A_Admin.SetGuildClubId("X")"#).unwrap();
        env.exec(&format!("A_Admin.SetGuildClubId({cleared})"))
            .unwrap();
        assert_eq!(probes(&env).0, scenario);
    }
    env.exec("A_Admin.LeaveGuild()").unwrap();
    assert_eq!(probes(&env).0, None, "no guild, no club id");
}

#[test]
fn admin_toggles_officer_flag() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetGuildIsOfficer(true)").unwrap();
    assert!(probes(&env).1);
    env.exec("A_Admin.SetGuildIsOfficer(false)").unwrap();
    assert!(!probes(&env).1);
}

#[test]
fn admin_toggles_can_speak_flag() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetGuildCanSpeakInChat(false)").unwrap();
    assert!(!probes(&env).2);
    env.exec("A_Admin.SetGuildCanSpeakInChat(true)").unwrap();
    assert!(probes(&env).2);
}

#[test]
fn no_arg_setters_default_to_true() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetGuildCanSpeakInChat(false)").unwrap();
    env.exec("A_Admin.SetGuildIsOfficer()").unwrap();
    env.exec("A_Admin.SetGuildCanSpeakInChat()").unwrap();
    let (_, officer, can_speak) = probes(&env);
    assert!(officer);
    assert!(can_speak);
}

#[test]
fn other_c_guild_info_members_remain_nil() {
    let env = WowLuaEnv::new().unwrap();
    let result: String = env
        .eval(
            r#"
            if C_GuildInfo.SomeUnimplementedMember ~= nil then
                return "fabricated_member"
            end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

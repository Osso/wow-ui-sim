//! C_GuildInfo Demote/SetLeader/Disband request submission on Retail 12.1.5 and Forever.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use wow_ui_sim::c_api::c_guild_info::GuildRequest;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::GuildMember;

fn guild_master_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.world.guild_player_rank = 0;
        sim.world.guild_members = vec![GuildMember {
            name: "Alice".into(),
            guid: None,
            rank_index: 2,
            online: true,
            offline_hours: 0,
        }];
        sim.guild_request_inputs.transport_available = true;
    }
    env
}

#[test]
fn leadership_requests_submit_resolved_names_without_mutating_roster() {
    let env = guild_master_env();
    env.exec(
        r#"
        C_GuildInfo.Demote('aLiCe')
        C_GuildInfo.Demote('Nobody')
        C_GuildInfo.SetLeader('Bob')
        C_GuildInfo.Disband()
    "#,
    )
    .unwrap();
    let sim = env.state().borrow();
    assert_eq!(
        sim.guild_request_inputs.submitted,
        vec![
            GuildRequest::Demote("Alice".into()),
            GuildRequest::SetLeader("Bob".into()),
            GuildRequest::Disband,
        ]
    );
    assert_eq!(sim.world.guild_members[0].rank_index, 2);
    assert!(sim.world.guild_name.is_some());
}

#[test]
fn leadership_requests_validate_names_and_respect_gates() {
    let env = guild_master_env();
    let (missing, too_long): (bool, bool) = env
        .eval(
            "return not pcall(C_GuildInfo.Demote), \
             not pcall(C_GuildInfo.Demote, string.rep('x', 49))",
        )
        .unwrap();
    assert!(missing && too_long);
    env.state().borrow_mut().world.guild_player_rank = 1;
    env.exec("C_GuildInfo.SetLeader('Bob')").unwrap();
    env.state()
        .borrow_mut()
        .guild_request_inputs
        .action_disabled = true;
    env.exec("C_GuildInfo.Disband()").unwrap();
    assert!(
        env.state()
            .borrow()
            .guild_request_inputs
            .submitted
            .is_empty()
    );
}

/// The requests after the player joins a guild with `rank` and asks for a new leader.
fn requests_after_joining(rank: &str) -> Vec<GuildRequest> {
    let env = WowLuaEnv::new().unwrap();
    env.state()
        .borrow_mut()
        .guild_request_inputs
        .transport_available = true;
    env.exec(&format!(
        "C_GuildInfo.Leave() C_GuildInfo.SetLeader('Early') \
         A_Admin.JoinGuild('Knights of Dawn', '{rank}', 2) C_GuildInfo.SetLeader('Bob')"
    ))
    .unwrap();
    env.state().borrow().guild_request_inputs.submitted.clone()
}

#[test]
fn only_the_leader_of_a_joined_guild_can_pass_the_leadership() {
    assert_eq!(
        requests_after_joining("Guild Leader"),
        [GuildRequest::SetLeader("Bob".into())]
    );
    assert!(requests_after_joining("Member").is_empty());
}

fn accept_guild_member_dialogs(env: &WowLuaEnv) {
    env.exec(
        r#"
        local box = CreateFrame('EditBox', nil, UIParent)
        local dialog = { GetEditBox = function() return box end }
        local member = {guid = 'Player-1-00000ABC'}
        box:SetText('public note')
        StaticPopupDialogs.SET_GUILDPLAYERNOTE.OnAccept(dialog, member)
        box:SetText('officer note')
        StaticPopupDialogs.SET_GUILDOFFICERNOTE.OnAccept(dialog, member)
        StaticPopupDialogs.REMOVE_GUILDMEMBER.OnAccept(dialog, member)
        StaticPopupDialogs.REMOVE_GUILDMEMBER.OnAccept(dialog, {guid = 'Player-1-00000DEF'})
    "#,
    )
    .unwrap();
}

#[test]
fn original_guild_note_and_remove_callbacks_deliver_known_guids() {
    let env = guild_master_env();
    env.state().borrow_mut().addon_base_paths = vec![crate::common::blizzard_ui_dir()];
    crate::common::supply_empty_forever_spellbook_outfits(&env);
    crate::common::load_game_startup_inventory(&env);
    env.state().borrow_mut().world.guild_members[0].guid = Some("Player-1-00000ABC".into());
    accept_guild_member_dialogs(&env);
    let sim = env.state().borrow();
    let guid = "Player-1-00000ABC".to_owned();
    assert_eq!(
        sim.guild_request_inputs.submitted,
        vec![
            GuildRequest::SetNote {
                guid: guid.clone(),
                note: "public note".into(),
                is_public: true
            },
            GuildRequest::SetNote {
                guid: guid.clone(),
                note: "officer note".into(),
                is_public: false
            },
            GuildRequest::RemoveMember(guid),
        ]
    );
    assert_eq!(sim.world.guild_members.len(), 1);
}

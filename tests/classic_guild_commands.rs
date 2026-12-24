//! Guild commands of the older clients change the roster and tell the panels.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::event_log;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

/// The player is the guild master of a guild with an officer and two members.
fn guild_env() -> WowLuaEnv {
    let env = classic_env();
    env.exec(
        r#"
        A_Admin.SetGuildInfo('Vault Keepers', 'Guild Leader', 3)
        A_Admin.SetGuildRoster(string.format([[ [
            {"name":"%s","guid":"%s","rankIndex":1,"online":true},
            {"name":"Birch","guid":"Player-1-000000B1","rankIndex":2,"online":true},
            {"name":"Cedar","guid":"Player-1-000000C1","rankIndex":3,"online":true}
        ] ]], UnitName('player'), UnitGUID('player')))

        function typeLine(text)
            local editBox = DEFAULT_CHAT_FRAME.editBox
            editBox:SetText(text)
            editBox:SendText()
        end
        -- The roster gives zero-based ranks.
        function rankOf(index)
            return (select(3, GetGuildRosterInfo(index)))
        end
        "#,
    )
    .unwrap();
    env.process_timers().expect("deliver the startup events");
    event_log::install(&env);
    env
}

fn assert_no_lua_errors(env: &WowLuaEnv) {
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

#[test]
fn a_demoted_member_loses_one_rank_down_to_the_lowest() {
    let env = guild_env();
    env.exec("typeLine('/gdemote birch'); assert(rankOf(2) == 2)")
        .unwrap();
    assert_eq!(event_log::count_after_pass(&env, "GUILD_ROSTER_UPDATE"), 1);
    event_log::take(&env);
    env.exec(
        r#"
        C_GuildInfo.Demote('Birch')
        C_GuildInfo.Demote('Nobody')
        C_GuildInfo.Demote(UnitName('player'))
        assert(rankOf(1) == 0 and rankOf(2) == 2)
        "#,
    )
    .unwrap();
    assert_eq!(event_log::count_after_pass(&env, "GUILD_ROSTER_UPDATE"), 0);
    assert_no_lua_errors(&env);
}

#[test]
fn the_guild_master_passes_the_leadership_once() {
    let env = guild_env();
    env.exec(
        r#"
        C_GuildInfo.SetLeader('Nobody')
        assert(IsGuildLeader())
        typeLine('/gleader Cedar')
        assert(rankOf(3) == 0 and rankOf(1) == 1)
        assert(not IsGuildLeader() and select(2, GetGuildInfo('player')) == 'Officer')
        C_GuildInfo.SetLeader('Birch')
        assert(rankOf(2) == 1, 'only the guild master gives the leadership')
        "#,
    )
    .unwrap();
    assert_eq!(event_log::count_after_pass(&env, "GUILD_ROSTER_UPDATE"), 1);
    assert_no_lua_errors(&env);
}

#[test]
fn the_note_dialog_writes_the_public_note() {
    let env = guild_env();
    env.exec(
        r#"
        local guid = 'Player-1-000000B1'
        local data = { guid = guid, currentNote = '' }
        local dialog = StaticPopup_Show('SET_GUILDPLAYERNOTE', nil, nil, data)
        dialog:GetEditBox():SetText('Herbs')
        dialog:GetButton1():Click()
        local function notes()
            local _, _, _, _, _, _, public, officer = GetGuildRosterInfo(2)
            return public, officer
        end
        assert(notes() == 'Herbs')

        A_Admin.SetGuildIsOfficer(false)
        C_GuildInfo.SetNote(guid, 'Late', false)
        assert(select(2, notes()) == '', 'an officer note needs the right')
        A_Admin.SetGuildIsOfficer(true)
        C_GuildInfo.SetNote(guid, 'Late', false)
        assert(notes() == 'Herbs' and select(2, notes()) == 'Late')
        "#,
    )
    .unwrap();
    assert_eq!(event_log::count_after_pass(&env, "GUILD_ROSTER_UPDATE"), 2);
    assert_no_lua_errors(&env);
}

#[test]
fn only_the_guild_master_disbands_the_guild() {
    let env = guild_env();
    env.exec(
        r#"
        typeLine('/gdisband')
        local dialog = select(2, StaticPopup_Visible('CONFIRM_GUILD_DISBAND'))
        dialog:GetButton1():Click()
        assert(not IsInGuild() and GetNumGuildMembers() == 0)
        "#,
    )
    .unwrap();
    assert!(
        event_log::take(&env).contains(&"PLAYER_GUILD_UPDATE|player".to_string()),
        "the guild tag of the player changes"
    );
    assert_no_lua_errors(&env);

    let env = guild_env();
    env.exec(
        r#"
        C_GuildInfo.SetLeader('Birch')
        C_GuildInfo.Disband()
        assert(IsInGuild())
        "#,
    )
    .unwrap();
}

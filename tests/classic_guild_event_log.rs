//! The stock guild event log of `FriendsFrame.lua` (`GuildEventLog_Update`).
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath"
))]

use crate::common::panel_fixtures::setup_env_with_inputs;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::GuildEvent;

fn joined(player: String) -> GuildEvent {
    GuildEvent {
        event_type: "join".into(),
        player1: player,
        player2: None,
        rank_name: None,
        year: 0,
        month: 0,
        day: 0,
        hour: 1,
    }
}

/// The open log of a guild with `count` events, the newest one last.
fn open_log(count: usize) -> WowLuaEnv {
    let env = setup_env_with_inputs(|env| {
        let mut state = env.state().borrow_mut();
        state.world.guild_name = Some("Heroes of Azeroth".into());
        state.world.guild_rank = Some("Member".into());
        state.world.guild_events = (1..=count)
            .map(|index| joined(format!("Player{index:04}")))
            .collect();
    });
    env.exec(
        r#"
        ToggleFriendsFrame(3)
        ToggleGuildEventLog()
        assert(GuildEventLogFrame:IsVisible(), "the log is open")
        "#,
    )
    .expect("open the stock guild event log");
    env
}

#[test]
fn the_log_shows_the_newest_event_first() {
    open_log(2)
        .exec(
            r#"
            local text = GuildEventMessage:GetText() or ""
            local newest, oldest = text:find("Player0002", 1, true), text:find("Player0001", 1, true)
            assert(newest and oldest and newest < oldest, text)
            "#,
        )
        .unwrap();
}

#[test]
fn a_long_log_stops_before_the_field_size() {
    // The stock loop counts the written text. `GetText` is shorter: its plural codes are resolved.
    open_log(400)
        .exec(
            r#"
            local text = GuildEventMessage:GetText() or ""
            assert(#text <= GuildEventMessage:GetFieldSize() and #text > 6500, #text)
            assert(text:find("Player0400", 1, true) and not text:find("Player0001", 1, true))
            "#,
        )
        .unwrap();
}

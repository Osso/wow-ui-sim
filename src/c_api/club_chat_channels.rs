//! Community stream channels in the shared chat-channel list.
use super::club_changes::stream_id_arg;
use super::club_members::{read_club, string_arg};
use super::helpers::set_table_array;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table};
use crate::lua_api::state::ChatChannel;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

fn channel_prefix(club_id: &str) -> String {
    format!("Community:{club_id}:")
}

pub(super) fn add_channel(state: &mut LuaState) -> LuaResult<u32> {
    let id = stream_id_arg(state)?;
    let Some(club) = read_club(state)? else {
        return Ok(0);
    };
    if club.streams.iter().any(|stream| stream.id == id) {
        let name = format!("{}{id}", channel_prefix(&club.id));
        let mut sim = borrow_state_mut(state)?;
        if !sim.chat_channels.iter().any(|channel| channel.name == name) {
            sim.chat_channels.push(ChatChannel {
                name,
                ..ChatChannel::default()
            });
        }
    }
    Ok(0)
}

pub(super) fn stream_ids(state: &mut LuaState) -> LuaResult<u32> {
    let club_id = string_arg(state, 1)?;
    let prefix = channel_prefix(&club_id);
    let ids: Vec<u64> = borrow_state(state)?
        .chat_channels
        .iter()
        .filter_map(|channel| stream_id_for_channel(&channel.name, &prefix))
        .collect();
    let table = create_table(state);
    for (index, id) in ids.into_iter().enumerate() {
        set_table_array(state, table, index as i64 + 1, Val::Num(id as f64));
    }
    state.push(table);
    Ok(1)
}

fn stream_id_for_channel(channel: &str, prefix: &str) -> Option<u64> {
    channel.strip_prefix(prefix)?.parse().ok()
}

pub(super) fn remove_channels(
    state: &LuaState,
    club_id: &str,
    stream_id: Option<u64>,
) -> LuaResult<()> {
    let prefix = channel_prefix(club_id);
    let keep = |name: &str| match (stream_id_for_channel(name, &prefix), stream_id) {
        (Some(id), Some(removed)) => id != removed,
        (Some(_), None) => false,
        (None, _) => true,
    };
    let mut sim = borrow_state_mut(state)?;
    sim.chat_channels.retain(|channel| keep(&channel.name));
    for window in sim.chat_windows.values_mut() {
        window.channels.retain(|name| keep(name));
        window.channel_names.retain(|name| keep(name));
    }
    Ok(())
}

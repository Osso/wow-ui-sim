use super::host_chat_inputs::{DiscordChatInfo, HostChatArgument, HostChatMessage};
use crate::event::EventArg;
use crate::lua_api::methods::create_string;
#[cfg(feature = "retail-12-1-0")]
use crate::lua_api::methods::{create_table, table_set};
use rilua::Val;
use rilua::vm::state::LuaState;

// Zero-based positions of NeverSecret payloads in cached ChatInfoDocumentation.
pub fn never_secret_argument(index: usize) -> bool {
    matches!(index, 2 | 3 | 5 | 6 | 7 | 8 | 9 | 10 | 13 | 14 | 15 | 16)
}

/// `ChatMessageEventParams` positions before `discordInfo` (12.1.0 payload 18).
const DISCORD_INFO_POSITION: usize = 17;

/// Missing leading payloads are nil so Blizzard's `arg18` read finds discordInfo.
#[cfg(feature = "retail-12-1-0")]
pub fn append_discord_info(state: &mut LuaState, arguments: &mut Vec<Val>, info: &DiscordChatInfo) {
    arguments.resize(DISCORD_INFO_POSITION, Val::Nil);
    // INFERRED: the struct is never secret-wrapped, including during lockdown.
    let table = create_table(state);
    state.push(table);
    for (name, text) in [
        ("globalName", &info.global_name),
        ("lastOnlineGUID", &info.last_online_guid),
        ("lastOnlineName", &info.last_online_name),
        ("forwardedMessage", &info.forwarded_message),
    ] {
        let value = create_string(state, text);
        table_set(state, table, name, value);
    }
    table_set(state, table, "userID", Val::Num(info.user_id));
    table_set(
        state,
        table,
        "type",
        Val::Num(f64::from(info.display_name_type)),
    );
    for (name, flag) in [
        ("hasAttachment", info.has_attachment),
        ("hasPoll", info.has_poll),
        ("hasEmbed", info.has_embed),
        ("hasSticker", info.has_sticker),
        ("hasEmoji", info.has_emoji),
        ("hasError", info.has_error),
        ("hasForwardedMessage", info.has_forwarded_message),
        ("fromDiscord", info.from_discord),
    ] {
        table_set(state, table, name, Val::Bool(flag));
    }
    arguments.push(table);
}

#[cfg(not(feature = "retail-12-1-0"))]
pub fn append_discord_info(_: &mut LuaState, _: &mut Vec<Val>, _: &DiscordChatInfo) {}

pub fn validate_host_chat_classification(message: &HostChatMessage) -> crate::Result<()> {
    if message.arguments.len() > DISCORD_INFO_POSITION {
        return Err(
            rilua::runtime_error("host chat payload exceeds ChatMessageEventParams").into(),
        );
    }
    for (index, argument) in message.arguments.iter().enumerate() {
        if argument.secret && never_secret_argument(index) {
            return Err(
                rilua::runtime_error("host chat NeverSecret payload cannot be secret").into(),
            );
        }
    }
    Ok(())
}

pub fn push_host_chat_argument(
    state: &mut LuaState,
    argument: &HostChatArgument,
    lockdown_secret: bool,
) -> Val {
    let secret = argument.secret || lockdown_secret;
    let value = match &argument.value {
        EventArg::String(text) if secret => {
            rilua::table_security::wrap_host_secret_string(state, text)
        }
        EventArg::Number(number) if secret => {
            rilua::table_security::wrap_host_secret_number(state, *number)
        }
        EventArg::Boolean(value) if secret => {
            rilua::table_security::wrap_host_secret_bool(state, *value)
        }
        EventArg::String(text) => create_string(state, text),
        EventArg::Number(number) => Val::Num(*number),
        EventArg::Boolean(value) => Val::Bool(*value),
        EventArg::Nil => Val::Nil,
    };
    // Root every allocation through all listeners, nested dispatch and GC.
    state.push(value);
    value
}

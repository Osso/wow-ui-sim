//! Forever outbound intent records. Acceptance is local simulator policy, not
//! network delivery or native throttling. See docs/specs/addon-messages.md.

#[cfg(any(feature = "client-wowforever", feature = "retail-12-0-0"))]
use super::ensure_namespace;
use crate::lua_api::SimState;
use crate::lua_api::globals::message_verbs::queue_returned_addon_message;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::MessageLogEntry;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::table_security::is_secret_value;
// Forever's pinned BattleNetDocumentation.lua:303 declares `SendGameData` with
// `SecretArguments = "AllowedWhenUntainted"`, the same contract Retail uses.
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
use rilua::table_security::unwrap_secret;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

// Enum.SendAddonMessageResult values from pinned ChatConstantsDocumentation.
const SUCCESS: u32 = 0;
const INVALID_PREFIX: u32 = 1;
const INVALID_MESSAGE: u32 = 2;
#[cfg(any(feature = "client-wowforever", feature = "retail-12-0-0"))]
const INVALID_CHAT_TYPE: u32 = 4;
#[cfg(any(feature = "client-wowforever", feature = "retail-12-0-0"))]
const NOT_IN_GROUP: u32 = 5;
#[cfg(any(feature = "client-wowforever", feature = "retail-12-0-0"))]
const TARGET_REQUIRED: u32 = 6;
const GENERAL_ERROR: u32 = 9;
#[cfg(any(feature = "client-wowforever", feature = "retail-12-0-0"))]
const NOT_IN_GUILD: u32 = 10;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
const LOCKDOWN: u32 = 11;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
const TARGET_OFFLINE: u32 = 12;
const PREFIX_BYTE_LIMIT: usize = 16;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
const COMMENTATOR_PREFIX_BYTE_LIMIT: usize = 15;
#[cfg(any(feature = "client-wowforever", feature = "retail-12-0-0"))]
const CHAT_BYTE_LIMIT: usize = 255;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
const BNET_BYTE_LIMIT: usize = 4078;

#[cfg(feature = "client-wowforever")]
pub(super) fn register_chat(state: &mut LuaState) -> LuaResult<()> {
    let table = ensure_namespace(state, "C_ChatInfo")?;
    table_set_rust_fn_static(state, table, "SendAddonMessage", send_addon_message)?;
    register_chat_logged(state)
}

pub(super) fn register_chat_logged(state: &mut LuaState) -> LuaResult<()> {
    let table = ensure_namespace(state, "C_ChatInfo")?;
    table_set_rust_fn_static(
        state,
        table,
        "SendAddonMessageLogged",
        send_addon_message_logged,
    )
}

#[cfg(feature = "bnet-chat")]
pub(super) fn register_bnet_chat(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "SendWhisper", send_whisper)?;
    table_set_rust_fn_static(state, namespace, "SetCustomMessage", set_custom_message)
}

#[cfg(feature = "bnet-chat")]
fn send_whisper(state: &mut LuaState) -> LuaResult<u32> {
    let account = unwrap_secret(state, stack_val(state, 1))?;
    let Val::Num(account) = account else {
        return Err(rilua::runtime_error("bnetAccountID must be a number"));
    };
    let text = read_string(state, unwrap_secret(state, stack_val(state, 2))?, 2)?;
    // INFERRED: local acceptance requires a known online account and <=4078 bytes.
    // Chat lockdown shares the simulator's existing messaging restriction input.
    let accepted = {
        let sim = borrow_state(state)?;
        !chat_is_locked(&sim)
            && account.is_finite()
            && text.len() <= BNET_BYTE_LIMIT
            && sim.bnet_friends.iter().any(|friend| {
                f64::from(friend.bnet_account_id) == account
                    && !friend.appear_offline
                    && friend.game_accounts.iter().any(|game| game.is_online)
            })
    };
    if accepted {
        append_record(
            state,
            "bnet_whisper",
            String::new(),
            text,
            String::new(),
            account.to_string(),
        )?;
    }
    state.push(Val::Bool(accepted));
    Ok(1)
}

#[cfg(feature = "bnet-chat")]
fn chat_is_locked(sim: &SimState) -> bool {
    #[cfg(feature = "retail-12-0-5")]
    {
        sim.chat_messaging_lockdown
    }
    #[cfg(not(feature = "retail-12-0-5"))]
    {
        let _ = sim;
        false
    }
}

#[cfg(feature = "bnet-chat")]
fn set_custom_message(state: &mut LuaState) -> LuaResult<u32> {
    let text = read_string(state, unwrap_secret(state, stack_val(state, 1))?, 1)?;
    // INFERRED: bounded local broadcast, not a remote Battle.net acknowledgement.
    let accepted = text.len() <= BNET_BYTE_LIMIT && !chat_is_locked(&*borrow_state(state)?);
    if accepted {
        borrow_state_mut(state)?.bnet_custom_message = text;
    }
    state.push(Val::Bool(accepted));
    Ok(1)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub(super) fn send_game_data(state: &mut LuaState) -> LuaResult<u32> {
    // The VM authenticates secret access without clearing caller taint.
    let account = unwrap_secret(state, stack_val(state, 1))?;
    let Val::Num(account) = account else {
        return Err(rilua::runtime_error("gameAccountID must be a number"));
    };
    let prefix = read_string(state, unwrap_secret(state, stack_val(state, 2))?, 2)?;
    let data = read_string(state, unwrap_secret(state, stack_val(state, 3))?, 3)?;
    let result = {
        let sim = borrow_state(state)?;
        validate_bnet(&sim, account, &prefix, &data)
    };
    if result == SUCCESS {
        append_record(
            state,
            "bnet_game_data",
            prefix,
            data,
            String::new(),
            account.to_string(),
        )?;
    }
    push_result(state, result)
}

#[cfg(feature = "retail-12-0-0")]
pub(super) fn register_retail_chat(state: &mut LuaState) -> LuaResult<()> {
    let table = ensure_namespace(state, "C_ChatInfo")?;
    table_set_rust_fn_static(state, table, "SendAddonMessage", send_retail_addon_message)
}

/// Compatibility publication for the shipped CooldownBroadcaster consumer.
/// VERIFIED absent natively on Retail 70688; UNKNOWN on Retail 70783 and
/// Forever 70707. Body semantics follow cleanroom Q16-Q25; secret-argument
/// mode is UNKNOWN and not modelled. See the retire-97 spec.
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub(super) fn register_commentator_chat(state: &mut LuaState) -> LuaResult<()> {
    let table = ensure_namespace(state, "C_Commentator")?;
    table_set_rust_fn_static(
        state,
        table,
        "SendAddonMessage",
        send_commentator_addon_message,
    )?;
    if crate::client_profile::ACTIVE_INTERFACE_VERSION >= 120005 {
        table_set_rust_fn_static(
            state,
            table,
            "SendAddonMessageLogged",
            send_commentator_addon_message_logged,
        )?;
    }
    Ok(())
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn send_commentator_addon_message(state: &mut LuaState) -> LuaResult<u32> {
    send_commentator_chat(state, "C_Commentator.SendAddonMessage")
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn send_commentator_addon_message_logged(state: &mut LuaState) -> LuaResult<u32> {
    send_commentator_chat(state, "C_Commentator.SendAddonMessageLogged")
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn send_commentator_chat(state: &mut LuaState, function: &str) -> LuaResult<u32> {
    let usage = format!("Usage: local result = {function}(params)");
    let prefix = read_commentator_string(state, 1, &usage)?;
    let message = read_commentator_string(state, 2, &usage)?;
    let channel = read_commentator_optional(state, 3, "PARTY", &usage)?;
    let target = read_commentator_optional(state, 4, "", &usage)?;
    let result = commentator_result(state, &prefix, &message, &channel, &target)?;
    if result == SUCCESS {
        append_record(state, "commentator_addon", prefix, message, channel, target)?;
    }
    push_result(state, result)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn commentator_result(
    state: &mut LuaState,
    prefix: &str,
    message: &str,
    channel: &str,
    target: &str,
) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    // VERIFIED order (Q22): parse, lockdown gate, helper. Mode byte 2 is
    // the supplied spectating scenario; the predicate is the same state
    // behind AreOutgoingAddonChatMessagesRestricted.
    if sim.spectating && sim.outgoing_addon_chat_restricted {
        return Ok(LOCKDOWN);
    }
    Ok(validate_commentator(&sim, prefix, message, channel, target))
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn validate_commentator(
    sim: &SimState,
    prefix: &str,
    message: &str,
    channel: &str,
    target: &str,
) -> u32 {
    if prefix.is_empty() || prefix.len() > COMMENTATOR_PREFIX_BYTE_LIMIT {
        return INVALID_PREFIX;
    }
    if message.is_empty() || message.len() > CHAT_BYTE_LIMIT {
        return INVALID_MESSAGE;
    }
    validate_chat_routing(sim, channel, target)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn validate_chat_routing(sim: &SimState, channel: &str, target: &str) -> u32 {
    match channel {
        "PARTY" if !sim.party_group_active => NOT_IN_GROUP,
        "RAID" if !crate::lua_api::globals::unit_api::is_raid_group(sim) => NOT_IN_GROUP,
        "GUILD" if sim.world.guild_name.is_none() => NOT_IN_GUILD,
        "WHISPER" if target.is_empty() => TARGET_REQUIRED,
        "PARTY" | "RAID" | "GUILD" | "WHISPER" => SUCCESS,
        "CHANNEL" | "INSTANCE_CHAT" => GENERAL_ERROR,
        _ => INVALID_CHAT_TYPE,
    }
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn read_commentator_optional(
    state: &LuaState,
    index: i32,
    default: &str,
    usage: &str,
) -> LuaResult<String> {
    if matches!(stack_val(state, index), Val::Nil) {
        Ok(default.to_owned())
    } else {
        read_commentator_string(state, index, usage)
    }
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn read_commentator_string(state: &LuaState, index: i32, usage: &str) -> LuaResult<String> {
    match stack_val(state, index) {
        Val::Str(reference) => string_bytes(state, reference, index),
        Val::Num(number) => Ok(format_number_argument(number)),
        _ => Err(rilua::runtime_error(usage)),
    }
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn string_bytes(
    state: &LuaState,
    reference: rilua::vm::gc::arena::GcRef<rilua::vm::string::LuaString>,
    index: i32,
) -> LuaResult<String> {
    let bytes = state
        .gc
        .string_arena
        .get(reference)
        .ok_or_else(|| {
            rilua::runtime_error(format!("string at argument {index} has been collected"))
        })?
        .data();
    std::str::from_utf8(bytes)
        .map(str::to_owned)
        .map_err(|_| rilua::runtime_error(format!("string at argument {index} is not valid UTF-8")))
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn format_number_argument(number: f64) -> String {
    // VERIFIED (Q19): lua_tolstring conversion. Val display is the VM
    // %.14g formatter, so -2e14 formats as "-2e+14" (6 bytes).
    format!("{}", Val::Num(number))
}

#[cfg(feature = "client-wowforever")]
fn send_addon_message(state: &mut LuaState) -> LuaResult<u32> {
    send_chat(state, "addon")
}

fn send_addon_message_logged(state: &mut LuaState) -> LuaResult<u32> {
    send_chat(state, "addon_logged")
}

fn send_chat(state: &mut LuaState, kind: &str) -> LuaResult<u32> {
    for index in 1..=4 {
        if is_secret_value(state, stack_val(state, index)) {
            return Err(rilua::runtime_error(
                "addon chat does not allow secret arguments",
            ));
        }
    }
    let prefix = read_string(state, stack_val(state, 1), 1)?;
    let message = read_string(state, stack_val(state, 2), 2)?;
    let channel = read_optional_string(state, 3)?.unwrap_or_else(|| "PARTY".into());
    let target = read_optional_string(state, 4)?.unwrap_or_default();
    let result = {
        let sim = borrow_state(state)?;
        validate_chat(&sim, &prefix, &message, &channel, &target)
    };
    if result == SUCCESS {
        accept_chat(state, kind, prefix, message, channel, target)?;
    }
    push_result(state, result)
}

/// Record an accepted message, and queue the event that its sender receives.
/// `ChatInfoDocumentation.lua` gives both events the same payload.
fn accept_chat(
    state: &mut LuaState,
    kind: &str,
    prefix: String,
    message: String,
    channel: String,
    target: String,
) -> LuaResult<()> {
    let event = if kind == "addon_logged" {
        "CHAT_MSG_ADDON_LOGGED"
    } else {
        "CHAT_MSG_ADDON"
    };
    queue_returned_addon_message(
        &mut *borrow_state_mut(state)?,
        event,
        prefix.clone(),
        message.clone(),
        &channel,
        &target,
    );
    append_record(state, kind, prefix, message, channel, target)
}

fn read_string(state: &LuaState, value: Val, index: i32) -> LuaResult<String> {
    let Val::Str(reference) = value else {
        return Err(rilua::runtime_error(format!(
            "argument {index} must be a string"
        )));
    };
    let bytes = state
        .gc
        .string_arena
        .get(reference)
        .ok_or_else(|| {
            rilua::runtime_error(format!("string at argument {index} has been collected"))
        })?
        .data();
    // MessageLogEntry stores Rust strings, matching the existing bridge boundary.
    std::str::from_utf8(bytes)
        .map(str::to_owned)
        .map_err(|_| rilua::runtime_error(format!("string at argument {index} is not valid UTF-8")))
}

fn read_optional_string(state: &LuaState, index: i32) -> LuaResult<Option<String>> {
    match stack_val(state, index) {
        Val::Nil => Ok(None),
        value => read_string(state, value, index).map(Some),
    }
}

fn validate_payload(prefix: &str, message: &str, limit: usize) -> u32 {
    if prefix.is_empty() || prefix.len() > PREFIX_BYTE_LIMIT {
        INVALID_PREFIX
    } else if message.len() > limit {
        INVALID_MESSAGE
    } else {
        SUCCESS
    }
}

#[cfg(feature = "retail-12-0-0")]
fn send_retail_addon_message(state: &mut LuaState) -> LuaResult<u32> {
    const FUNCTION: &str = "C_ChatInfo.SendAddonMessage";
    const USAGE: &str = "Usage: local result = C_ChatInfo.SendAddonMessage(params)";
    let prefix = read_retail_string(state, 1, FUNCTION, USAGE)?;
    let message = read_retail_string(state, 2, FUNCTION, USAGE)?;
    let channel = read_retail_optional_string(state, 3, "PARTY", FUNCTION, USAGE)?;
    let target = read_retail_optional_string(state, 4, "", FUNCTION, USAGE)?;
    let result = {
        let sim = borrow_state(state)?;
        validate_chat(&sim, &prefix, &message, &channel, &target)
    };
    if result == SUCCESS {
        accept_chat(state, "addon", prefix, message, channel, target)?;
    }
    push_result(state, result)
}

#[cfg(feature = "retail-12-0-0")]
fn read_retail_string(
    state: &LuaState,
    index: i32,
    function: &str,
    usage: &str,
) -> LuaResult<String> {
    let value = stack_val(state, index);
    if rilua::table_security::is_secret_value(state, value) {
        let reason = format!("{usage}. Secret values are not allowed for this argument.");
        return Err(super::helpers::bad_argument(index, function, &reason));
    }
    let bytes = super::helpers::read_untainted_string_argument(state, index, function, usage)?;
    String::from_utf8(bytes).map_err(|_| super::helpers::bad_argument(index, function, usage))
}

#[cfg(feature = "retail-12-0-0")]
fn read_retail_optional_string(
    state: &LuaState,
    index: i32,
    default: &str,
    function: &str,
    usage: &str,
) -> LuaResult<String> {
    if matches!(stack_val(state, index), Val::Nil) {
        Ok(default.to_owned())
    } else {
        read_retail_string(state, index, function, usage)
    }
}

#[cfg(any(feature = "client-wowforever", feature = "retail-12-0-0"))]
fn validate_chat(sim: &SimState, prefix: &str, message: &str, channel: &str, target: &str) -> u32 {
    let result = validate_payload(prefix, message, CHAT_BYTE_LIMIT);
    if result != SUCCESS {
        return result;
    }
    // Routing/result mappings are inferred, using the existing group/guild model.
    match channel {
        "PARTY" if !sim.party_group_active => NOT_IN_GROUP,
        "RAID" if !crate::lua_api::globals::unit_api::is_raid_group(sim) => NOT_IN_GROUP,
        "GUILD" if sim.world.guild_name.is_none() => NOT_IN_GUILD,
        "WHISPER" if target.is_empty() => TARGET_REQUIRED,
        "PARTY" | "RAID" | "GUILD" | "WHISPER" => SUCCESS,
        "CHANNEL" | "INSTANCE_CHAT" => GENERAL_ERROR,
        _ => INVALID_CHAT_TYPE,
    }
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn validate_bnet(sim: &SimState, account: f64, prefix: &str, data: &str) -> u32 {
    let result = validate_payload(prefix, data, BNET_BYTE_LIMIT);
    if result != SUCCESS {
        return result;
    }
    if !account.is_finite() || account <= 0.0 || account.fract() != 0.0 || account > i32::MAX as f64
    {
        return GENERAL_ERROR;
    }
    let online = sim
        .bnet_friends
        .iter()
        .flat_map(|friend| &friend.game_accounts)
        .any(|game| game.game_account_id == account as i32 && game.is_online);
    if online { SUCCESS } else { TARGET_OFFLINE }
}

fn append_record(
    state: &mut LuaState,
    kind: &str,
    prefix: String,
    message: String,
    channel: String,
    target: String,
) -> LuaResult<()> {
    borrow_state_mut(state)?.message_log.push(MessageLogEntry {
        kind: kind.into(),
        prefix,
        message,
        channel,
        target,
    });
    Ok(())
}

fn push_result(state: &mut LuaState, result: u32) -> LuaResult<u32> {
    state.push(Val::Num(result as f64));
    Ok(1)
}

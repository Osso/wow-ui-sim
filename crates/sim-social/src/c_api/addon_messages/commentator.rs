//! Addon messages of `C_Commentator`.

use super::*;
use sim_base::lua_api::globals::real::usage_errors::usage_error;

const COMMENTATOR_PREFIX_BYTE_LIMIT: usize = 15;
const LOCKDOWN: u32 = 11;
/// Compatibility publication for the shipped CooldownBroadcaster consumer.
/// VERIFIED absent natively on Retail 70688; UNKNOWN on Retail 70783 and
/// Forever 70707. Body semantics follow cleanroom Q16-Q25; secret-argument
/// mode is UNKNOWN and not modelled. See the retire-97 spec.
pub fn register_commentator_chat(state: &mut LuaState) -> LuaResult<()> {
    let table = ensure_namespace(state, "C_Commentator")?;
    table_set_rust_fn_static(
        state,
        table,
        "SendAddonMessage",
        send_commentator_addon_message,
    )?;
    table_set_rust_fn_static(
        state,
        table,
        "SendAddonMessageLogged",
        send_commentator_addon_message_logged,
    )
}

fn send_commentator_addon_message(state: &mut LuaState) -> LuaResult<u32> {
    send_commentator_chat(state, "C_Commentator.SendAddonMessage")
}

fn send_commentator_addon_message_logged(state: &mut LuaState) -> LuaResult<u32> {
    send_commentator_chat(state, "C_Commentator.SendAddonMessageLogged")
}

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

fn read_commentator_string(state: &LuaState, index: i32, usage: &str) -> LuaResult<String> {
    match stack_val(state, index) {
        Val::Str(reference) => string_bytes(state, reference, index),
        Val::Num(number) => Ok(format_number_argument(number)),
        _ => Err(usage_error(state, index, usage)),
    }
}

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

fn format_number_argument(number: f64) -> String {
    // VERIFIED (Q19): lua_tolstring conversion. Val display is the VM
    // %.14g formatter, so -2e14 formats as "-2e+14" (6 bytes).
    format!("{}", Val::Num(number))
}

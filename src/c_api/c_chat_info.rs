//! `C_ChatInfo` queries and the chat lockdown producer guard.
// C_ChatInfo.IsLoggingChat: ChatInfoDocumentation.lua:363.

use crate::c_api::ensure_namespace;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
#[cfg(modern_retail_api)]
use rilua::runtime_error;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

mod emotes;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_ChatInfo")?;
    register_chat_channel_roster(state, namespace)?;
    #[cfg(modern_retail_api)]
    {
        table_set_rust_fn_static(state, namespace, "GetColorForChatType", chat_type_color)?;
        table_set_rust_fn_static(state, namespace, "GetClubStreamIDs", community_stream_ids)?;
    }
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    register_modern_chat_members(state, namespace)?;
    #[cfg(not(feature = "client-wrath"))]
    register_chat_requests(state, namespace)?;
    // 3.3.5 has the emote request as a global.
    #[cfg(feature = "client-wrath")]
    table_set_rust_fn_static(state, state.global, "DoEmote", emotes::do_emote)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(state, namespace, "IsLoggingChat", is_logging_chat)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(state, namespace, "IsLoggingCombat", is_logging_combat)?;
    #[cfg(classic_client_api)]
    table_set_rust_fn_static(state, namespace, "ReportServerLag", report_server_lag)?;
    // Forever 70707 ChatInfoDocumentation.lua:485 declares the same expression arguments.
    #[cfg(not(feature = "client-wrath"))]
    {
        super::chat_expressions::register(state)?;
        super::chat_decoration::register(state)?;
    }
    Ok(())
}

/// `/perfreport`: a report to the server without an answer. The simulator has no server.
#[cfg(any(modern_retail_api, classic_client_api))]
pub(super) fn report_server_lag(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_modern_chat_members(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    super::default_zone_channels::register(state, namespace)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "RequestCanLocalWhisperTarget",
        request_can_whisper,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "CanPlayerSpeakLanguage",
        can_speak_language,
    )
}

/// The requests of a chat line, which every client but 3.3.5 declares.
#[cfg(not(feature = "client-wrath"))]
fn register_chat_requests(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    emotes::register(state, namespace)?;
    register_chat_link_responses(state, namespace)?;
    // ChatInfoDocumentation.lua:11 in both modern profiles; R88h199 verifies separate state.
    table_set_rust_fn_static(
        state,
        namespace,
        "AreOutgoingAddonChatMessagesRestricted",
        outgoing_addon_chat_restricted,
    )
}

/// VERIFIED (clean-room 508-B): the reply is an event with the GUID and an
/// `Enum.ChatWhisperTargetStatus`. INFERRED: a unit that the simulator knows can get a whisper, and
/// each other player is offline.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn request_can_whisper(state: &mut LuaState) -> LuaResult<u32> {
    use crate::event::{Event, EventArg};
    use crate::lua_api::globals::targeting_verbs::target_snapshot_for_guid;
    use crate::lua_api::methods::borrow_state_mut;
    use crate::lua_bridge::FromStack;
    const CAN_WHISPER: f64 = 0.0;
    const OFFLINE: f64 = 2.0;
    let guid = String::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let known = target_snapshot_for_guid(&sim, &guid).is_some_and(|unit| unit.is_player);
    let status = if known { CAN_WHISPER } else { OFFLINE };
    sim.events.push(Event {
        name: "CAN_LOCAL_WHISPER_TARGET_RESPONSE".to_string(),
        args: vec![EventArg::String(guid), EventArg::Number(status)],
    });
    Ok(0)
}

#[cfg(not(feature = "client-wrath"))]
fn outgoing_addon_chat_restricted(state: &mut LuaState) -> LuaResult<u32> {
    let restricted = borrow_state(state)?.outgoing_addon_chat_restricted;
    state.push(Val::Bool(restricted));
    Ok(1)
}

// INFERRED: the existing channel model includes the local player followed
// by sorted invited members; only return GUIDs supplied by known identity state.
fn register_chat_channel_roster(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "GetChannelRosterInfo",
        channel_roster_info,
    )
}

#[cfg(not(feature = "client-wrath"))]
fn register_chat_link_responses(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    // Both pinned ChatInfoDocumentation.lua:40, 554.
    table_set_rust_fn_static(
        state,
        namespace,
        "DropCautionaryChatMessage",
        drop_cautionary,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "SendCautionaryChatMessage",
        confirm_cautionary,
    )
}

#[cfg(not(feature = "client-wrath"))]
fn drop_cautionary(state: &mut LuaState) -> LuaResult<u32> {
    respond_to_cautionary(state, false)
}

#[cfg(not(feature = "client-wrath"))]
fn confirm_cautionary(state: &mut LuaState) -> LuaResult<u32> {
    respond_to_cautionary(state, true)
}

#[cfg(not(feature = "client-wrath"))]
fn respond_to_cautionary(state: &mut LuaState, confirm: bool) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let id = i64::from_stack(state, 1)?;
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    // Record a local response only, not remote acceptance or message delivery.
    if let Some(response @ None) = sim.cautionary_chat_messages.get_mut(&id) {
        *response = Some(confirm);
    }
    Ok(0)
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) fn register_cautionary_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder
        .set_function("SetCautionaryChatMessagePending", set_cautionary_pending)?
        .set_function("GetCautionaryChatMessageResponse", get_cautionary_response)
}

#[cfg(not(feature = "client-wrath"))]
fn set_cautionary_pending(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let id = i64::from_stack(state, 1)?;
    crate::lua_api::methods::borrow_state_mut(state)?
        .cautionary_chat_messages
        .insert(id, None);
    Ok(0)
}

#[cfg(not(feature = "client-wrath"))]
fn get_cautionary_response(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let id = i64::from_stack(state, 1)?;
    let response = borrow_state(state)?
        .cautionary_chat_messages
        .get(&id)
        .copied();
    state.push(Val::Bool(response == Some(None)));
    state.push(response.flatten().map_or(Val::Nil, Val::Bool));
    Ok(2)
}

fn channel_roster_info(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::create_string;
    use crate::lua_bridge::FromStack;
    let channel = u32::from_stack(state, 1)?;
    let row = u32::from_stack(state, 2)?;
    let Some((name, owner, moderator, guid)) =
        channel_roster_row(&*borrow_state(state)?, channel, row)
    else {
        return Ok(0);
    };
    let name = create_string(state, &name);
    let guid = guid.map_or(Val::Nil, |guid| create_string(state, &guid));
    state.push(name);
    state.push(Val::Bool(owner));
    state.push(Val::Bool(moderator));
    state.push(guid);
    Ok(4)
}

fn channel_roster_row(
    sim: &crate::lua_api::SimState,
    channel: u32,
    row: u32,
) -> Option<(String, bool, bool, Option<String>)> {
    let channel = crate::lua_api::globals::real::display_channels::display_channel_at(
        sim,
        channel.checked_sub(1)? as usize,
    )?;
    let name = if row == 1 {
        &sim.player.name
    } else {
        channel.members.iter().nth(row.checked_sub(2)? as usize)?
    };
    let owner = channel.owner.as_ref() == Some(name);
    let moderator = owner || channel.moderators.contains(name);
    let guid = if row == 1 {
        crate::lua_api::globals::unit_misc::existing_guid_for_unit(sim, "player")
    } else {
        None
    };
    Some((name.clone(), owner, moderator, guid))
}

/// Explicit rejection is simulator policy; native error wording is unknown.
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(crate) fn reject_chat_messaging_lockdown(
    state: &mut LuaState,
    operation: &str,
) -> LuaResult<()> {
    if borrow_state(state)?.chat_messaging_lockdown {
        return Err(runtime_error(format!(
            "{operation} is blocked during chat messaging lockdown"
        )));
    }
    Ok(())
}

// Pinned ChatInfoDocumentation.lua:209; the original club-removal handler
// queries registered chat channels while the club record has already gone.
#[cfg(modern_retail_api)]
fn community_stream_ids(state: &mut LuaState) -> LuaResult<u32> {
    use super::club_chat_channels::{channel_prefix, stream_id_for_channel};
    use super::helpers::set_table_array;
    use crate::lua_api::methods::create_table;
    let club_id = super::club_members::string_arg(state, 1)?;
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

// The user's ChangeChatColor value, else the native default; nil for an unknown type.
#[cfg(modern_retail_api)]
fn chat_type_color(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::chat_window_verbs::chat_colors::color_of;
    let value =
        rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, 1))?;
    let Val::Str(key) = value else {
        return Err(runtime_error("GetColorForChatType: expected chat type"));
    };
    let key = state
        .gc
        .string_arena
        .get(key)
        .ok_or_else(|| runtime_error("missing chat type"))?;
    let key = std::str::from_utf8(key.data())
        .map_err(|_| runtime_error("GetColorForChatType: invalid chat type"))?
        .to_uppercase();
    let color = color_of(&*borrow_state(state)?, &key);
    let Some((red, green, blue)) = color else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let create_color = crate::c_api::global_val(state, "CreateColor");
    let rgba = [
        Val::Num(red.into()),
        Val::Num(green.into()),
        Val::Num(blue.into()),
        Val::Num(1.0),
    ];
    let color = crate::lua_api::methods::call_function_state(state, create_color, &rgba)?;
    state.push(color);
    Ok(1)
}

// Retail ChatInfoDocumentation.lua:372–380. INFERRED: advanced is the independent CVar.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_logging_combat(state: &mut LuaState) -> LuaResult<u32> {
    let (enabled, advanced) = {
        let sim = borrow_state(state)?;
        (
            sim.session_logging.combat,
            sim.cvars.get_bool("advancedCombatLogging"),
        )
    };
    state.push(Val::Bool(enabled));
    state.push(Val::Bool(advanced));
    Ok(2)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_logging_chat(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.session_logging.chat;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(all(test, feature = "client-retail"))]
#[test]
fn chat_logging_query_tracks_session_toggle() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        LoggingChat(true)
        assert(C_ChatInfo.IsLoggingChat() == true)
        LoggingChat(false)
        assert(C_ChatInfo.IsLoggingChat() == false)
    "#,
        )
        .unwrap();
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn can_speak_language(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let id = i32::from_stack(state, 1)?;
    let observed = borrow_state(state)?
        .chat_language_eligibility
        .get(&id)
        .copied();
    let eligible = match observed {
        Some(value) => value,
        None => crate::lua_api::globals::real::player_languages::has_racial_language(state, id)?,
    };
    state.push(Val::Bool(eligible));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn register_language_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function("SetChatLanguageEligibility", set_chat_language_eligibility)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_chat_language_eligibility(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let id = i32::from_stack(state, 1)?;
    let eligible = Option::<bool>::from_stack(state, 2)?;
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    if let Some(eligible) = eligible {
        sim.chat_language_eligibility.insert(id, eligible);
    } else {
        sim.chat_language_eligibility.remove(&id);
    }
    Ok(0)
}

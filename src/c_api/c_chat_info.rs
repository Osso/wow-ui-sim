//! `C_ChatInfo` queries and the chat lockdown producer guard.
#[cfg(modern_retail_api)]
use sim_social::c_api::c_chat_info::chat_type_color;
#[cfg(modern_retail_api)]
use sim_social::c_api::c_chat_info::community_stream_ids;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_social::c_api::c_chat_info::is_logging_chat;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_social::c_api::c_chat_info::is_logging_combat;
#[cfg(not(feature = "client-wrath"))]
use sim_social::c_api::c_chat_info::outgoing_addon_chat_restricted;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_social::c_api::c_chat_info::register_cautionary_admin;
use sim_social::c_api::c_chat_info::register_chat_channel_roster;
#[cfg(not(feature = "client-wrath"))]
use sim_social::c_api::c_chat_info::register_chat_link_responses;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_social::c_api::c_chat_info::register_language_admin;
#[cfg(any(modern_retail_api, classic_client_api))]
#[cfg(classic_client_api)]
pub(super) use sim_social::c_api::c_chat_info::report_server_lag;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_social::c_api::c_chat_info::request_can_whisper;
// C_ChatInfo.IsLoggingChat: ChatInfoDocumentation.lua:363.

use crate::c_api::ensure_namespace;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use rilua::Val;
use rilua::vm::state::LuaState;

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
    super::emotes::register(state, namespace)?;
    register_chat_link_responses(state, namespace)?;
    // ChatInfoDocumentation.lua:11 in both modern profiles; R88h199 verifies separate state.
    table_set_rust_fn_static(
        state,
        namespace,
        "AreOutgoingAddonChatMessagesRestricted",
        outgoing_addon_chat_restricted,
    )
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

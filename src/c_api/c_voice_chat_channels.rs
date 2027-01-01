//! Host channel snapshots and independent global voice activity inputs.
//! Channel selectors preserve opaque community identifiers.
//! No voice transport, membership mutation or chat-lockdown secrecy model.

pub use sim_base::c_api::c_voice_chat_channels::VoiceChannel;
pub use sim_base::c_api::c_voice_chat_channels::VoiceMember;
use sim_social::c_api::c_voice_chat_channels::by_stream;
use sim_social::c_api::c_voice_chat_channels::by_type;
use sim_social::c_api::c_voice_chat_channels::query_transcribing;
mod members;
mod transcription;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_VoiceChat")?;
    table_set_rust_fn_static(state, namespace, "IsTranscribing", query_transcribing)?;
    table_set_rust_fn_static(state, namespace, "GetChannelForChannelType", by_type)?;
    table_set_rust_fn_static(state, namespace, "GetChannelForCommunityStream", by_stream)?;
    members::register(state)?;
    transcription::register(state, namespace)
}

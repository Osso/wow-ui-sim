use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_social::c_api::c_voice_chat_channels::members::find_member;
use sim_social::c_api::c_voice_chat_channels::members::get_guid;
use sim_social::c_api::c_voice_chat_channels::members::get_id;
use sim_social::c_api::c_voice_chat_channels::members::get_info;
use sim_social::c_api::c_voice_chat_channels::members::get_name;
use sim_social::c_api::c_voice_chat_channels::members::get_volume;
use sim_social::c_api::c_voice_chat_channels::members::is_local;
use sim_social::c_api::c_voice_chat_channels::members::is_muted;
use sim_social::c_api::c_voice_chat_channels::members::is_muted_for_all;
use sim_social::c_api::c_voice_chat_channels::members::is_silenced;
use sim_social::c_api::c_voice_chat_channels::members::local_active_info;
use sim_social::c_api::c_voice_chat_channels::members::local_id;
use sim_social::c_api::c_voice_chat_channels::members::set_mute;
use sim_social::c_api::c_voice_chat_channels::members::set_volume;
use sim_social::c_api::c_voice_chat_channels::members::toggle_mute;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = crate::c_api::ensure_namespace(state, "C_VoiceChat")?;
    table_set_rust_fn_static(state, namespace, "GetMemberGUID", get_guid)?;
    table_set_rust_fn_static(state, namespace, "GetMemberID", get_id)?;
    table_set_rust_fn_static(state, namespace, "GetMemberInfo", get_info)?;
    table_set_rust_fn_static(state, namespace, "GetMemberName", get_name)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetLocalPlayerActiveChannelMemberInfo",
        local_active_info,
    )?;
    table_set_rust_fn_static(state, namespace, "SetPortraitTexture", set_portrait)?;
    table_set_rust_fn_static(state, namespace, "GetLocalPlayerMemberID", local_id)?;
    table_set_rust_fn_static(state, namespace, "IsMemberLocalPlayer", is_local)?;
    table_set_rust_fn_static(state, namespace, "IsMemberSilenced", is_silenced)?;
    table_set_rust_fn_static(state, namespace, "GetMemberVolume", get_volume)?;
    table_set_rust_fn_static(state, namespace, "SetMemberVolume", set_volume)?;
    table_set_rust_fn_static(state, namespace, "IsMemberMuted", is_muted)?;
    table_set_rust_fn_static(state, namespace, "IsMemberMutedForAll", is_muted_for_all)?;
    table_set_rust_fn_static(state, namespace, "SetMemberMuted", set_mute)?;
    table_set_rust_fn_static(state, namespace, "ToggleMemberMuted", toggle_mute)
}

/// `SetPortraitTexture(textureObject, memberID, channelID)`.
/// VERIFIED (clean-room answer 508): an unknown member leaves the texture as it is.
/// INFERRED: a member without a unit gets the unknown portrait.
fn set_portrait(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::real::portraits::{apply_portrait_file, apply_unit_portrait};
    use crate::lua_api::globals::utility_system_spell::guid_unit_token;
    let texture = crate::lua_bridge::stack_val(state, 1);
    let Some(member) = find_member(state, 2, 3)? else {
        return Ok(0);
    };
    match guid_unit_token(state, &member.guid) {
        Some(unit) => apply_unit_portrait(state, texture, &unit),
        None => apply_portrait_file(state, texture, None),
    }
}

use super::lookups::{read_guid, read_realm_address, read_text_bytes};
use super::pending_error;
use crate::c_api::c_store_glue;
use crate::c_api::store_vas_model::StoreVasRequest;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(super) use sim_base::c_api::c_store_secure_vas::requests::advance_request_sequence;
pub(super) use sim_base::c_api::c_store_secure_vas::requests::submit_if_connected;
use sim_quests::c_api::c_store_secure_vas::requests::REQUEST_CHARACTER_FOLLOW;
use sim_quests::c_api::c_store_secure_vas::requests::REQUEST_REALM_GUILD;
use sim_quests::c_api::c_store_secure_vas::requests::VALIDATE_BNET;
use sim_quests::c_api::c_store_secure_vas::requests::realm_guild_request;

pub(super) fn validate_bnet_transfer(state: &mut LuaState) -> LuaResult<u32> {
    if c_store_glue::restricted_call(state)? {
        return Ok(0);
    }
    let account_name = read_text_bytes(state, 1, VALIDATE_BNET)?;
    let sequence = advance_request_sequence(state)?;
    let request = StoreVasRequest::BnetTransferValidation {
        sequence,
        account_name,
    };
    submit_if_connected(state, request)?;
    pending_error(state, VALIDATE_BNET)?;
    Ok(0)
}

pub(super) fn request_realm_guild_master_info(state: &mut LuaState) -> LuaResult<u32> {
    if c_store_glue::restricted_call(state)? {
        return Ok(0);
    }
    let realm_address = read_realm_address(state, 1, REQUEST_REALM_GUILD)?;
    let request = realm_guild_request(state, realm_address)?;
    submit_if_connected(state, request)?;
    pending_error(state, REQUEST_REALM_GUILD)?;
    Ok(0)
}

pub(super) fn request_character_guild_follow_info(state: &mut LuaState) -> LuaResult<u32> {
    if c_store_glue::restricted_call(state)? {
        return Ok(0);
    }
    let guid = read_guid(state, 1, REQUEST_CHARACTER_FOLLOW)?;
    let realm_address = read_realm_address(state, 2, REQUEST_CHARACTER_FOLLOW)?;
    let request = StoreVasRequest::CharacterGuildFollowInfo {
        guid,
        realm_address,
    };
    submit_if_connected(state, request)?;
    pending_error(state, REQUEST_CHARACTER_FOLLOW)?;
    Ok(0)
}

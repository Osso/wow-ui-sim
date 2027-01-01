use crate::c_api::store_guid::parse;
use crate::c_api::store_vas_model::StoreVasRequest;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub const VALIDATE_BNET: &str = "ValidateBnetTransfer";
pub const REQUEST_REALM_GUILD: &str = "RequestRealmGuildMasterInfo";
pub const REQUEST_CHARACTER_FOLLOW: &str = "RequestCharacterGuildFollowInfo";

pub fn realm_guild_request(state: &LuaState, realm_address: u32) -> LuaResult<StoreVasRequest> {
    let sim = borrow_state(state)?;
    let characters = sim
        .store_glue
        .store_secure
        .vas
        .characters
        .iter()
        .filter(|character| character.realm_address == realm_address)
        .filter_map(|character| character.guid.as_deref())
        .map(|guid| parse(guid.as_bytes()))
        .collect();
    Ok(StoreVasRequest::RealmGuildMasterInfo {
        realm_address,
        character_guids: characters,
    })
}

use super::requests::request_character_guild_follow_info;
use crate::c_api::c_store_glue::{Member, publish_namespace};
use crate::client_profile::ACTIVE;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_social::c_api::c_store_secure_vas::shop_queries::MEMBERS;
use sim_social::c_api::c_store_secure_vas::shop_queries::get_guild_follow_info;

const GUILD_FOLLOW_MEMBERS: &[Member] = &[
    (
        "GetVASGuildFollowInfoForCharacterByGUID",
        get_guild_follow_info,
    ),
    (
        "RequestCharacterGuildFollowInfo",
        request_character_guild_follow_info,
    ),
];

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE.shares_retail_12_api() {
        publish_namespace(state, "C_StoreSecure", GUILD_FOLLOW_MEMBERS)?;
    }
    publish_namespace(state, "C_StoreSecure", MEMBERS)
}

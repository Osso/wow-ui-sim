use rilua::LuaResult;
use rilua::vm::state::LuaState;
#[cfg(modern_retail_api)]
use sim_items::c_api::c_guild_info::recipes::register_reply_globals;
use sim_items::c_api::c_guild_info::recipes::register_requests;
use sim_items::c_api::c_guild_info::recipes::request_member_recipes;
use sim_items::c_api::c_guild_info::recipes::request_recipe_members;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(modern_retail_api)]
    register_reply_globals(state)?;
    if !crate::client_profile::registers_retail_12_1_models() {
        return register_requests(state);
    }
    use crate::c_api::register_namespace_function_from_r88y as publish;
    // Retail GuildInfoDocumentation.lua:237–263.
    publish(
        state,
        "C_GuildInfo",
        "QueryGuildMemberRecipes",
        request_member_recipes,
    )?;
    publish(
        state,
        "C_GuildInfo",
        "QueryGuildMembersForRecipe",
        request_recipe_members,
    )
}

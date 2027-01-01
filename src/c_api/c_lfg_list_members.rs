use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub use sim_base::c_api::c_lfg_list_members::LfgSearchMember;
pub(crate) use sim_social::c_api::c_lfg_list_members::get_search_result_player_info;
pub(crate) use sim_social::c_api::c_lfg_list_members::register_admin;

pub(crate) fn register_retail(state: &mut LuaState) -> LuaResult<()> {
    if !crate::client_profile::registers_retail_12_1_models() {
        return Ok(());
    }
    // Retail LFGListInfoDocumentation.lua:428–443.
    super::register_namespace_function_from_r88y(
        state,
        "C_LFGList",
        "GetSearchResultPlayerInfo",
        get_search_result_player_info,
    )
}

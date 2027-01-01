use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub use sim_base::c_api::modified_instance::ModifiedInstanceInfo;
use sim_system::c_api::modified_instance::read_modified_instance;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if matches!(ACTIVE, ClientProfile::WowForever | ClientProfile::Ptr) {
        // Forever and PTR UIModifiedInstanceDocumentation.lua:11.
        let ns = super::ensure_namespace(state, "C_ModifiedInstance")?;
        return crate::lua_bridge::table_set_rust_fn_static(
            state,
            ns,
            "GetModifiedInstanceInfoFromMapID",
            read_modified_instance,
        );
    }
    if !crate::client_profile::registers_retail_12_1_models() {
        return Ok(());
    }
    // Retail UIModifiedInstanceDocumentation.lua:11–24,35–44.
    super::register_namespace_function_from_r88y(
        state,
        "C_ModifiedInstance",
        "GetModifiedInstanceInfoFromMapID",
        read_modified_instance,
    )
}

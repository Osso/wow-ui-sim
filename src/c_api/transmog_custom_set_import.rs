use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_housing::c_api::transmog_custom_set_import::extract_ids;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if matches!(ACTIVE, ClientProfile::WowForever | ClientProfile::Mists) {
        // TransmogDocumentation.lua:26. INFERRED shared v1 serialization.
        let table = super::ensure_namespace(state, "C_Transmog")?;
        return crate::lua_bridge::table_set_rust_fn_static(
            state,
            table,
            "ExtractTransmogIDList",
            extract_ids,
        );
    }
    if !crate::client_profile::registers_retail_12_1_models() {
        return Ok(());
    }
    // Retail TransmogDocumentation.lua:26–38.
    super::register_namespace_function_from_r88y(
        state,
        "C_Transmog",
        "ExtractTransmogIDList",
        extract_ids,
    )
}

use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
pub use sim_system::c_api::c_photo_sharing::admin_set_photo_sharing_authorized;
pub use sim_system::c_api::c_photo_sharing::admin_set_photo_sharing_enabled;
#[cfg(modern_retail_api)]
use sim_system::c_api::c_photo_sharing::clear_authorization;
use sim_system::c_api::c_photo_sharing::ensure_c_photo_sharing_table;
#[cfg(modern_retail_api)]
use sim_system::c_api::c_photo_sharing::get_status;
pub use sim_system::c_api::c_photo_sharing::is_authorized;
pub use sim_system::c_api::c_photo_sharing::is_enabled;

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    use rilua::LuaApiMut;
    let state = lua.state_mut();
    let table_ref = ensure_c_photo_sharing_table(state);
    table_set_rust_fn_static(state, table_ref, "IsAuthorized", is_authorized)?;
    table_set_rust_fn_static(state, table_ref, "IsEnabled", is_enabled)?;
    #[cfg(modern_retail_api)]
    {
        table_set_rust_fn_static(state, table_ref, "GetStatus", get_status)?;
        table_set_rust_fn_static(state, table_ref, "ClearAuthorization", clear_authorization)?;
        super::permanent_shims::c_photo_sharing_service::register(state, table_ref)?;
    }
    Ok(())
}

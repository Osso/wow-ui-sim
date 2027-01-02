//! Enum and constant globals: `Enum.*`, `Constants.*`, LE_* values.

use crate::client_profile::{ACTIVE_RETAIL_API_EPOCH, RetailApiEpoch};
use rilua::LuaApiMut;
use sim_system::lua_api::env_init::enums::RETAIL_12_0_0_POST_COMPAT_ENUM_OVERRIDES_LUA;
#[cfg(feature = "aura-instance-enumeration")]
use sim_system::lua_api::env_init::enums::ensure_global_table;
use sim_system::lua_api::env_init::enums::exec_source_in_both_environments;
pub(super) use sim_system::lua_api::env_init::enums::publish_documented_enums;
pub(super) use sim_system::lua_api::env_init::enums::publish_legacy_numbers;
use sim_system::lua_api::env_init::enums::register_base_constants;
use sim_system::lua_api::env_init::enums::register_classic_constant_overrides;
use sim_system::lua_api::env_init::enums::register_client_enums;
use sim_system::lua_api::env_init::enums::register_compat_constant_values;
#[cfg(feature = "client-wowforever")]
use sim_system::lua_api::env_init::enums::register_pinned_forever_enums;

mod documented;
mod generated;
mod screens;
pub(super) use generated::seal as seal_generated_enums;
pub(crate) use screens::publish_enums_for_screen;

pub(super) fn init_enum_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_client_enums(lua)?;
    register_profile_enum_values(lua)?;
    register_base_constants(lua)?;
    register_classic_constant_overrides(lua)?;
    register_compat_constant_values(lua)?;
    Ok(())
}

fn register_profile_enum_values(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    exec_source_in_both_environments(
        lua,
        include_str!("../../c_api/photo_sharing_upload_status.lua"),
    )?;
    crate::c_api::ptr_edit_mode_enums::register(lua.state_mut());
    crate::c_api::c_game_rules::native_enum::register(lua.state_mut())?;
    #[cfg(feature = "retail-12-0-5")]
    crate::c_api::patch_12_0_5_enums::register(lua.state_mut());
    #[cfg(feature = "client-wowforever")]
    {
        register_pinned_forever_enums(lua)?;
    }
    if ACTIVE_RETAIL_API_EPOCH == RetailApiEpoch::Retail12_0_0 {
        exec_source_in_both_environments(lua, RETAIL_12_0_0_POST_COMPAT_ENUM_OVERRIDES_LUA)?;
    }
    #[cfg(feature = "on-update-modes")]
    crate::c_api::on_update_modes::register(lua.state_mut());
    #[cfg(feature = "aura-instance-enumeration")]
    {
        let state = lua.state_mut();
        let enum_table = ensure_global_table(state, "Enum");
        crate::c_api::c_unit_auras::register_sound_trigger_enum(state, enum_table);
    }
    Ok(())
}

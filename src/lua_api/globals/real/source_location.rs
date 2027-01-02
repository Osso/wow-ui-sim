//! Retail and Forever source-location exclusions and capture for `CreateTexture` and `CreateFrame`.

use crate::lua_api::methods::registry_get;
use crate::lua_bridge::table_set_rust_fn_unpaired;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
use sim_system::lua_api::globals::real::source_location::ADD_SOURCE_LOCATION_EXCLUDE;
use sim_system::lua_api::globals::real::source_location::add_source_location_exclude;
pub(crate) use sim_system::lua_api::globals::real::source_location::capture_source_location;
pub(crate) use sim_system::lua_api::globals::real::source_location::record_element_line;

/// Publish separate ordinary and secure function objects for Retail flag 3.
pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        // VERIFIED R88h221: ordinary and conditional alternate publication.
        return crate::lua_api::globals::security::register_native_function_with_flags(
            lua,
            ADD_SOURCE_LOCATION_EXCLUDE,
            add_source_location_exclude,
            3,
        );
    }
    if crate::client_profile::has_secure_publication_table() {
        return register_retail(lua);
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        return Ok(());
    }
    LuaApiMut::register_function(
        lua,
        ADD_SOURCE_LOCATION_EXCLUDE,
        add_source_location_exclude,
    )
}

fn register_retail(lua: &mut rilua::Lua) -> LuaResult<()> {
    let flags = crate::c_api::verified_r88y_flag("_G", ADD_SOURCE_LOCATION_EXCLUDE)
        .ok_or_else(|| runtime_error("R88y flag is missing for AddSourceLocationExclude"))?;
    let (publish_global, publish_secure) =
        crate::lua_api::globals::security::native_registration_destinations(flags);
    if publish_global {
        LuaApiMut::register_function(
            lua,
            ADD_SOURCE_LOCATION_EXCLUDE,
            add_source_location_exclude,
        )?;
    }
    if publish_secure {
        let state = lua.state_mut();
        if let Val::Table(secure_environment) = registry_get(state, "__secureenv") {
            table_set_rust_fn_unpaired(
                state,
                secure_environment,
                ADD_SOURCE_LOCATION_EXCLUDE,
                add_source_location_exclude,
            )?;
        }
    }
    Ok(())
}

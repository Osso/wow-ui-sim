//! Lua bootstrap strings executed during environment initialisation.
//!
//! The actual Lua sources live in sibling `.lua` files so this Rust file
//! stays small — see `shared_bootstrap.lua` for the pre-addon stubs and
//! `runtime_surface_bootstrap.lua` for the large post-enum runtime surface.

use rilua::{LuaApiMut, Val};

const SHARED_BOOTSTRAP_LUA: &str = include_str!("shared_bootstrap.lua");
const RUNTIME_SURFACE_BOOTSTRAP_LUA: &str = include_str!("runtime_surface_bootstrap.lua");

pub(crate) fn init_shared_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(
        lua,
        "__wow_internal_projection_call",
        secure_projection_call,
    )?;
    let bootstrap = lua.load_bytes(SHARED_BOOTSTRAP_LUA.as_bytes(), "@shared-bootstrap")?;
    let secure_projection = LuaApiMut::get_global_val(lua, "__wow_internal_projection_call");
    #[cfg(feature = "forbidden-aspects")]
    let delegate_projection =
        crate::lua_api::script_object_transfer::delegate_projection(lua.state_mut());
    #[cfg(not(feature = "forbidden-aspects"))]
    let delegate_projection = Val::Nil;
    let args = shared_bootstrap_arguments(secure_projection, delegate_projection);
    lua.call_function(&bootstrap, &args)?;
    LuaApiMut::set_global_val(lua, "__wow_internal_projection_call", Val::Nil)?;
    #[cfg(any(
        all(feature = "retail-12-1-5", not(feature = "client-retail")),
        feature = "client-wowforever"
    ))]
    lua.exec(include_str!("texture_metatable.lua"))?;
    register_distinct_gfind(lua)
}

fn register_distinct_gfind(lua: &mut rilua::Lua) -> crate::Result<()> {
    use crate::lua_bridge::table_set_rust_fn_static;
    let table = {
        let state = lua.state_mut();
        match crate::c_api::global_val(state, "string") {
            rilua::Val::Table(table) => Some(table),
            _ => None,
        }
    };
    if let Some(table) = table {
        table_set_rust_fn_static(
            lua.state_mut(),
            table,
            "gfind",
            rilua::stdlib::string::str_gmatch,
        )?;
    }
    Ok(())
}

fn shared_bootstrap_arguments(secure_projection: Val, delegate_projection: Val) -> [Val; 9] {
    use crate::client_profile::{ACTIVE, ClientProfile};
    let (_, retire_glue_owner_defaults) = glue_bootstrap_retirements();
    [
        delegate_projection,
        Val::Bool(cfg!(feature = "retail-12-0-0")),
        secure_projection,
        Val::Bool(retire_glue_owner_defaults),
        Val::Bool(cfg!(feature = "client-retail")),
        Val::Bool(ACTIVE == ClientProfile::Retail),
        Val::Bool(matches!(
            ACTIVE,
            ClientProfile::Retail | ClientProfile::WowForever
        )),
        Val::Bool(matches!(
            ACTIVE,
            ClientProfile::Retail | ClientProfile::WowForever
        )),
        Val::Bool(
            crate::client_profile::is_active_retail_12_1_5() || ACTIVE == ClientProfile::WowForever,
        ),
    ]
}

fn secure_projection_call(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    if state.base >= state.top {
        return Ok(0);
    }
    let function = state.base;
    rilua::stdlib::taint::call_with_stack_taint(
        state,
        function,
        rilua::vm::callinfo::LUA_MULTRET,
        None,
    )?;
    Ok(state.top.saturating_sub(function) as u32)
}

pub(crate) fn init_runtime_surface_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    let bootstrap = lua.load_bytes(
        RUNTIME_SURFACE_BOOTSTRAP_LUA.as_bytes(),
        "@runtime_surface_bootstrap.lua",
    )?;
    lua.call_function(&bootstrap, &runtime_surface_arguments())?;
    Ok(())
}

fn runtime_surface_arguments() -> [Val; 11] {
    use crate::client_profile::{ACTIVE, ClientProfile};
    let (retire_pve_frame_bridge, retire_glue_owner_defaults) = glue_bootstrap_retirements();
    let classic_combat = matches!(
        ACTIVE,
        ClientProfile::Mists
            | ClientProfile::Era
            | ClientProfile::Anniversary
            | ClientProfile::WowForever
    );
    let vanilla = matches!(ACTIVE, ClientProfile::Era | ClientProfile::Anniversary);
    let retire_map_canvas_repairs = ACTIVE.uses_native_map_canvas_pin_refresh();
    // Keep order in sync with runtime_surface_bootstrap.lua's argument destructuring.
    [
        Val::Bool(classic_combat),
        Val::Bool(ACTIVE == ClientProfile::WowForever),
        Val::Bool(vanilla),
        Val::Bool(crate::c_api::c_store_glue::enabled()),
        Val::Bool(ACTIVE == ClientProfile::Retail),
        Val::Bool(ACTIVE == ClientProfile::Retail),
        Val::Bool(retire_pve_frame_bridge),
        Val::Bool(retire_glue_owner_defaults),
        Val::Bool(retire_map_canvas_repairs),
        Val::Bool(retire_map_canvas_repairs),
        Val::Bool(ACTIVE.uses_wowless_pass_geometry()),
    ]
}

/// Retire only in tested Glue profiles; Forever keeps its Group Finder bridge.
fn glue_bootstrap_retirements() -> (bool, bool) {
    use crate::client_profile::{ACTIVE, ClientProfile};
    let retire_pve_bridge = matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::Mists
    );
    let retire_glue_defaults = matches!(
        ACTIVE,
        ClientProfile::Retail
            | ClientProfile::Ptr
            | ClientProfile::WowForever
            | ClientProfile::Mists
    );
    (retire_pve_bridge, retire_glue_defaults)
}

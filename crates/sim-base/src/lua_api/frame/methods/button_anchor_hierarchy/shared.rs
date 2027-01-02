use crate::lua_api::globals::create_frame::helpers_shared::global_owns_name;
use crate::lua_api::globals::create_frame::helpers_shared::is_retail_secure_named_object_publication;
use crate::lua_api::globals::create_frame::helpers_shared::publish_global_name_if_vacant;
use crate::lua_api::globals::create_frame::helpers_shared::publish_named_object_to_global_env;
use crate::lua_api::globals::create_frame::helpers_shared::remember_ordinary_xml_name;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::frame_ref;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

fn publish_retail_secure_named_child(
    state: &mut LuaState,
    name: &str,
    child_ref: Val,
    hide_from_global_env: bool,
) -> LuaResult<()> {
    if !hide_from_global_env {
        publish_global_name_if_vacant(state, name, child_ref);
    }
    crate::lua_api::globals::security::publish_secure_env_key_if_vacant(state, name, child_ref)?;
    Ok(())
}

/// Which existing global keeps a name that a new child object declares.
#[derive(Clone, Copy)]
pub enum ExistingGlobalPolicy {
    /// The rule of named frames and regions.
    Native,
    /// Any non-nil value, simulator placeholders included.
    Keep,
    Replace,
}

fn publish_ordinary_named_child(
    state: &mut LuaState,
    name: &str,
    child_id: u64,
    child_ref: Val,
    policy: ExistingGlobalPolicy,
) -> LuaResult<()> {
    let published = match policy {
        ExistingGlobalPolicy::Native if global_owns_name(state, name)? => false,
        ExistingGlobalPolicy::Keep => publish_global_name_if_vacant(state, name, child_ref),
        ExistingGlobalPolicy::Native | ExistingGlobalPolicy::Replace => {
            publish_named_object_to_global_env(state, name, child_ref, false)?;
            true
        }
    };
    if published {
        remember_ordinary_xml_name(state, name, child_id)?;
    }
    Ok(())
}

fn named_child_global_publication_state(state: &mut LuaState) -> LuaResult<(bool, bool)> {
    if crate::client_profile::has_secure_publication_table() {
        let sim = borrow_state(state)?;
        return Ok((
            sim.loading_hide_from_global_env,
            is_retail_secure_named_object_publication(&sim),
        ));
    }
    Ok((false, false))
}

/// Publish a named texture, mask, line or font string.
pub fn bind_named_region_global(state: &mut LuaState, name: &str, region_id: u64) -> LuaResult<()> {
    bind_named_global_with_policy(state, name, region_id, ExistingGlobalPolicy::Native)
}

/// Publish a named animation group or control point.
pub fn bind_named_child_global(state: &mut LuaState, name: &str, child_id: u64) -> LuaResult<()> {
    bind_named_global_with_policy(state, name, child_id, ExistingGlobalPolicy::Replace)
}

pub fn bind_named_global_with_policy(
    state: &mut LuaState,
    name: &str,
    child_id: u64,
    policy: ExistingGlobalPolicy,
) -> LuaResult<()> {
    let (hide_from_global_env, retail_secure_xml_name) =
        named_child_global_publication_state(state)?;
    let child_ref = frame_ref(state, child_id)?;
    if retail_secure_xml_name {
        return publish_retail_secure_named_child(state, name, child_ref, hide_from_global_env);
    }
    publish_ordinary_named_child(state, name, child_id, child_ref, policy)
}

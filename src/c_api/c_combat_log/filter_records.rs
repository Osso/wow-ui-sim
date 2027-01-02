use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_social::c_api::c_combat_log::filter_records::FILTER_RECORDS_LUA;
use sim_social::c_api::c_combat_log::filter_records::does_object_match_filter;
use sim_social::c_api::c_combat_log::filter_records::restrict_secure_filter_writers;

/// Retain opaque filter requests; native matching and validation are UNKNOWN.
/// The documentation declares restricted Add/Clear functions without signatures.
/// See docs/specs/combat-log-event-filters.md before adding interpretation here.
pub(crate) fn register_filters(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    crate::c_api::ensure_namespace(state, "C_CombatLog")?;
    let secure = crate::client_profile::ACTIVE.shares_retail_12_api();
    let namespace = if secure {
        crate::c_api::ensure_secure_namespace(state, "C_CombatLogSecure")?
    } else {
        crate::c_api::ensure_namespace(state, "C_CombatLogSecure")?
    };
    register_object_match(state)?;
    lua.exec(FILTER_RECORDS_LUA)?;
    #[cfg(feature = "client-wrath")]
    crate::c_api::combat_log_history::register_wrath_globals(lua.state_mut())?;
    if crate::client_profile::has_secure_publication_table() {
        restrict_secure_filter_writers(lua.state_mut(), Val::Table(namespace));
    }
    Ok(())
}

fn register_object_match(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => {
            crate::c_api::register_namespace_function_from_r88y(
                state,
                "C_CombatLog",
                "DoesObjectMatchFilter",
                does_object_match_filter,
            )
        }
        _ => {
            // The CombatLogDocumentation.lua files declare the predicate; the masks are in
            // CombatLogConstantsDocumentation.lua.
            // INFERRED: the documented masks use the Retail group predicate.
            let ns = crate::c_api::ensure_namespace(state, "C_CombatLog")?;
            crate::lua_bridge::table_set_rust_fn_static(
                state,
                ns,
                "DoesObjectMatchFilter",
                does_object_match_filter,
            )
        }
    }
}

//! Combat-log filter records and the object predicate of the profiles that model them.

use super::{flag_word, object_matches_filter};
use crate::lua_api::methods::{call_function_state, table_get, table_set};
use rilua::vm::closure::{Closure, RustClosure};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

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
    if crate::client_profile::is_active_retail_12_1_5() {
        restrict_secure_filter_writers(lua.state_mut(), Val::Table(namespace));
    }
    Ok(())
}

fn restrict_secure_filter_writers(state: &mut LuaState, namespace: Val) {
    // CombatLogSecureDocumentation.lua:11 and :16 declare restricted writers.
    for member in ["AddEventFilter", "ClearEventFilters"] {
        let original = table_get(state, namespace, member);
        let mut handler = RustClosure::new(call_secure_filter_writer, member);
        handler.upvalues.push(original);
        let function = Val::Function(state.gc.alloc_closure(Closure::Rust(handler)));
        table_set(state, namespace, member, function);
    }
}

fn call_secure_filter_writer(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::real::protected_globals::refuse_tainted_caller;

    // INFERRED (R88h206): refuse before taking the filter arguments.
    if refuse_tainted_caller(state)? {
        return Ok(0);
    }
    let Val::Function(callee) = state.stack_get(state.call_stack[state.ci].func) else {
        return Err(rilua::runtime_error("missing secure filter handler"));
    };
    let Some(Closure::Rust(handler)) = state.gc.closures.get(callee) else {
        return Err(rilua::runtime_error("invalid secure filter handler"));
    };
    let original = handler.upvalues[0];
    let args: Vec<_> = (state.base..state.top)
        .map(|index| state.stack_get(index))
        .collect();
    call_function_state(state, original, &args)?;
    Ok(0)
}

fn does_object_match_filter(state: &mut LuaState) -> LuaResult<u32> {
    let mask = read_flag_word(state, 1)?;
    let flags = read_flag_word(state, 2)?;
    state.push(Val::Bool(object_matches_filter(mask, flags)));
    Ok(1)
}

fn read_flag_word(state: &LuaState, index: i32) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;

    // Lua bit.* produces signed 32-bit values; enum constants may be unsigned.
    let word = i64::from_stack(state, index)?;
    flag_word(word).ok_or_else(|| {
        rilua::runtime_error(format!("expected a CombatLogObject at argument {index}"))
    })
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

const FILTER_RECORDS_LUA: &str = r##"
local queries = {}

local function CopyFilterArguments(record)
    local copy = { n = record.n }
    for index = 1, record.n do
        copy[index] = record[index]
    end
    return copy
end

local function RegisterFilterRecords(namespace)
    local filters = {}
    namespace.AddEventFilter = function(...)
        filters[#filters + 1] = { n = select("#", ...), ... }
    end
    namespace.ClearEventFilters = function()
        filters = {}
    end
    queries[namespace] = function()
        local snapshot = {}
        for index, record in ipairs(filters) do
            snapshot[index] = CopyFilterArguments(record)
        end
        return snapshot
    end
end

-- VERIFIED on Retail, PTR and Forever (clean room answer 311, C): only the secure
-- environment has filters. The classic clients have them in both ordinary namespaces.
if rawget(_G, "C_CombatLogSecure") then
    RegisterFilterRecords(C_CombatLog)
    RegisterFilterRecords(C_CombatLogSecure)
else
    RegisterFilterRecords(__secureenv.C_CombatLogSecure)
end

-- Simulator diagnostic only, not a native filter query API. Keep records rooted
-- in closures, not untraced Rust Val fields. Public/secure stores stay separate.
function __wow_get_combat_log_event_filters(namespace)
    local query = queries[namespace]
    assert(query, "combat-log filter query requires a registered namespace")
    return query()
end
"##;

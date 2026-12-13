//! Combat-log filter records and profile publication boundaries.
//!
//! Current-event data belongs to Internal/Secure, not public C_CombatLog. Mark
//! the public member absent before generic namespace lookup can synthesize it.

#[cfg(feature = "client-wowforever")]
use crate::lua_api::methods::create_table;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
use crate::lua_api::methods::{call_function_state, table_get, table_set};
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
use rilua::LuaApiMut;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
use rilua::vm::closure::{Closure, RustClosure};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[cfg(feature = "rest-policy-flags")]
pub(crate) fn register_restriction(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_CombatLog")?;
    crate::lua_bridge::table_set_rust_fn_static(state, ns, "IsCombatLogRestricted", |s| {
        let restricted = crate::lua_api::methods::borrow_state(s)?.combat_log_restricted;
        s.push(Val::Bool(restricted));
        Ok(1)
    })
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn register_publication(state: &mut LuaState) -> LuaResult<()> {
    let public = super::ensure_namespace(state, "C_CombatLog")?;
    let removed = create_table(state);
    table_set(state, removed, "GetCurrentEventInfo", Val::Bool(true));
    table_set(state, Val::Table(public), "__wow_removed_keys", removed);
    Ok(())
}

/// Retain opaque filter requests; native matching and validation are UNKNOWN.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
/// The documentation declares restricted Add/Clear functions without signatures.
/// See docs/specs/combat-log-event-filters.md before adding interpretation here.
pub(crate) fn register_filters(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    super::ensure_namespace(state, "C_CombatLog")?;
    let secure = crate::client_profile::is_active_retail_12_1_5();
    let namespace = if secure {
        super::ensure_secure_namespace(state, "C_CombatLogSecure")?
    } else {
        super::ensure_namespace(state, "C_CombatLogSecure")?
    };
    register_object_match(state)?;
    lua.exec(FILTER_RECORDS_LUA)?;
    if secure {
        restrict_secure_filter_writers(lua.state_mut(), Val::Table(namespace));
    }
    Ok(())
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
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

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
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

// R88h138: VERIFIED 70688 arithmetic, INFERRED for 70783. The masks
// match Retail CombatLogConstantsDocumentation.lua:68–72.
const OBJECT_GROUPS: [u32; 4] = [0x000f, 0x00f0, 0x0300, 0xfc00];
const SPECIAL_OBJECT_GROUP: u32 = 0xffff_0000;

pub(super) fn object_matches_filter(mask: u32, flags: u32) -> bool {
    let shared = mask & flags;
    shared & SPECIAL_OBJECT_GROUP != 0 || OBJECT_GROUPS.iter().all(|group| shared & group != 0)
}

pub(super) fn flag_word(word: i64) -> Option<u32> {
    u32::try_from(word)
        .or_else(|_| i32::try_from(word).map(|signed| signed as u32))
        .ok()
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn does_object_match_filter(state: &mut LuaState) -> LuaResult<u32> {
    let mask = read_flag_word(state, 1)?;
    let flags = read_flag_word(state, 2)?;
    state.push(Val::Bool(object_matches_filter(mask, flags)));
    Ok(1)
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn read_flag_word(state: &LuaState, index: i32) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;

    // Lua bit.* produces signed 32-bit values; enum constants may be unsigned.
    let word = i64::from_stack(state, index)?;
    flag_word(word).ok_or_else(|| {
        rilua::runtime_error(format!("expected a CombatLogObject at argument {index}"))
    })
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn register_object_match(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    match ACTIVE {
        ClientProfile::Retail => super::register_namespace_function_from_r88y(
            state,
            "C_CombatLog",
            "DoesObjectMatchFilter",
            does_object_match_filter,
        ),
        ClientProfile::WowForever => {
            // Forever CombatLogDocumentation.lua:35 and CombatLogConstantsDocumentation.lua.
            // INFERRED: the documented masks use the Retail group predicate.
            let ns = super::ensure_namespace(state, "C_CombatLog")?;
            crate::lua_bridge::table_set_rust_fn_static(
                state,
                ns,
                "DoesObjectMatchFilter",
                does_object_match_filter,
            )
        }
        _ => Ok(()),
    }
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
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

RegisterFilterRecords(C_CombatLog)

-- Retail's secure namespace is a separate table from the public namespace.
-- Older profiles publish C_CombatLogSecure on the ordinary global table.
local secureNamespace = C_CombatLogSecure
if __secureenv and __secureenv.C_CombatLogSecure then
    secureNamespace = __secureenv.C_CombatLogSecure
end
RegisterFilterRecords(secureNamespace)

-- Simulator diagnostic only, not a native filter query API. Keep records rooted
-- in closures, not untraced Rust Val fields. Public/secure stores stay separate.
function __wow_get_combat_log_event_filters(namespace)
    local query = queries[namespace]
    assert(query, "combat-log filter query requires a registered namespace")
    return query()
end
"##;

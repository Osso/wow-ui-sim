//! Secure environment (secure_env.rs counterpart).
//!
//! `create_secure_environment` seeds one shared secure table from the fixed
//! 39-name native base, then `mark_secure` retargets secure addon chunks to it.
//! Table-valued base entries are shallow-copied. This is not a full `_G` copy
//! or a live overlay; later globals need secure registration or secure file
//! execution to appear in the table. Retail 12.1.5 and Forever keep this
//! strict base; other profiles then receive master's temporary `_G` snapshot
//! (`workarounds::temporary::secure_env_global_snapshot`).

use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
pub(crate) use sim_base::lua_api::globals::security::secure_env::SECURE_ENV_BASE_NAMES_KEY;
pub use sim_base::lua_api::globals::security::secure_env::mark_secure_state;
pub(crate) use sim_base::lua_api::globals::security::secure_env::native_registration_destinations;
use sim_base::lua_api::globals::security::secure_env::register_rust_function_and_secure_copy;
pub(crate) use sim_base::lua_api::globals::security::secure_env::register_unknown_allowlist_function;
pub(crate) use sim_base::lua_api::globals::security::secure_env::secure_env_table;
pub(crate) use sim_base::lua_api::globals::security::secure_env::set_secure_env_key_state;
use sim_base::lua_api::globals::security::secure_env::set_secure_env_value_if_present;

use crate::lua_api::methods::{registry_get, registry_set};
use crate::lua_bridge::{table_set_rust_fn, table_set_rust_fn_unpaired};

const CREATE_SECURE_ENV_LUA: &str = r##"
    local genv = _G
    local recordPublication = rawget(genv, "__wow_record_secure_global_publication")
    rawset(genv, "__wow_record_secure_global_publication", nil)

    local baseNames = {
        "assert", "bit", "date", "error", "forceinsecure",
        "GetCurrentEnvironment", "geterrorhandler", "getfenv",
        "GetGlobalEnvironment", "getmetatable", "ipairs", "issecure",
        "math", "next", "pairs", "pcall", "pcallwithenv", "rawget",
        "rawset", "securecall", "securecallfunction", "secureexecuterange",
        "select", "setfenv", "setmetatable", "string", "strcmputf8i",
        "strconcat", "strjoin", "strlenutf8", "strsplit", "table", "time",
        "tonumber", "tostring", "type", "unpack", "IsInGlobalEnvironment",
        "SwapToGlobalEnvironment",
    }
    local secureenv = {}
    local baseNameSet = {}
    for _, name in ipairs(baseNames) do
        baseNameSet[name] = true
        local value = rawget(genv, name)
        if type(value) == "table" then
            local clone = {}
            for key, field in pairs(value) do
                clone[key] = field
            end
            value = clone
        end
        rawset(secureenv, name, value)
    end
    secureenv._G = secureenv
    setmetatable(secureenv, {
        __newindex = function(t, key, value)
            rawset(t, key, value)
            if type(key) == "string" and value ~= nil and key:sub(1, 2) ~= "C_"
                    and type(recordPublication) == "function" then
                recordPublication(key)
            end
        end,
    })
    return secureenv, baseNameSet
	"##;

const LOG_SECURE_NIL_READS_LUA: &str = r##"
    local logNilSymbolAccess = rawget(_G, "__wow_log_nil_symbol_access")
    local isGlobalIndex = rawget(_G, "debug").isglobalindex
    getmetatable(rawget(_G, "__secureenv")).__index = function(_, key)
        if isGlobalIndex() then
            logNilSymbolAccess("__secureenv", key)
        end
        return nil
    end
"##;

// temporary: lt-635e. Keep the full snapshot private to secure-mode and replay chunks.
const CREATE_SECURE_REPLAY_ENV_LUA: &str = r##"
    local genv = _G
    local secureenv = rawget(genv, "__secureenv")
    if type(secureenv) ~= "table" then
        error("secure replay environment requires initialized secureenv")
    end

    local debugTable = rawget(genv, "debug")
    local logNilSymbolAccess = rawget(genv, "__wow_log_nil_symbol_access")
    local snapshot = {}
    for key, value in pairs(genv) do
        if key ~= "__secureenv" then
            snapshot[key] = value
        end
    end
    if type(snapshot.Enum) == "table" then
        local enumCopy = {}
        for key, value in pairs(snapshot.Enum) do
            enumCopy[key] = value
        end
        snapshot.Enum = enumCopy
    end

    local replayEnv = {}
    local values = {}
    local assigned = {}
    local enumeration = {}
    local originalRawget = rawget
    local originalRawset = rawset
    local originalPairs = pairs
    local originalNext = next

    local function assign(key, value)
        assigned[key] = true
        values[key] = value
        enumeration[key] = value
        secureenv[key] = value
    end

    local replayControlGlobals = {
        _G = true,
        rawget = true,
        rawset = true,
        pairs = true,
        next = true,
    }

    local function isReplayControlGlobal(key)
        return replayControlGlobals[key] == true
    end

    local function replayValue(key)
        if assigned[key] then
            return originalRawget(values, key)
        end
        if not isReplayControlGlobal(key) then
            local secureValue = originalRawget(secureenv, key)
            if secureValue ~= nil then
                return secureValue
            end
        end
        return originalRawget(snapshot, key)
    end

    local function replayRawget(target, key)
        if target ~= replayEnv then
            return originalRawget(target, key)
        end
        return replayValue(key)
    end

    local function replayRawset(target, key, value)
        if target ~= replayEnv then
            return originalRawset(target, key, value)
        end
        assign(key, value)
        return target
    end

    local function replayPairs(target)
        if target == replayEnv then
            return originalPairs(enumeration)
        end
        return originalPairs(target)
    end

    local function replayNext(target, key)
        if target == replayEnv then
            return originalNext(enumeration, key)
        end
        return originalNext(target, key)
    end

    snapshot.rawget = replayRawget
    snapshot.rawset = replayRawset
    snapshot.pairs = replayPairs
    snapshot.next = replayNext
    snapshot._G = replayEnv
    for key, value in originalPairs(snapshot) do
        enumeration[key] = value
    end

    setmetatable(replayEnv, {
        __index = function(_, key)
            local value = replayValue(key)
            if value == nil and type(logNilSymbolAccess) == "function" then
                local isGlobalIndex = debugTable and debugTable.isglobalindex
                if type(isGlobalIndex) == "function" and isGlobalIndex() then
                    -- The proxy is the secure global scope; report its misses as
                    -- secure globals (nil_symbol_reports.rs classifies "__secureenv").
                    logNilSymbolAccess("__secureenv", key)
                end
            end
            return value
        end,
        __newindex = function(_, key, value)
            assign(key, value)
        end,
    })
    return replayEnv
    "##;

/// Create the secure environment from the fixed native base list.
///
/// Table-valued base entries are shallow-copied. Later `_G` registrations do
/// not fall through; secure-visible exports must be written directly into secureenv.
pub fn create_secure_environment(lua: &mut rilua::Lua) -> LuaResult<()> {
    if matches!(LuaApiMut::get_global_val(lua, "__secureenv"), Val::Table(_)) {
        return Ok(());
    }

    // The chunk takes this function out of `_G`.
    LuaApiMut::register_function(
        lua,
        "__wow_record_secure_global_publication",
        crate::lua_api::globals::compat_overrides::record_secure_global_publication_callback,
    )?;
    let chunk = LuaApiMut::load(lua, CREATE_SECURE_ENV_LUA)?;
    let mut values = lua.call_function(&chunk, &[])?;
    let base_names = values
        .pop()
        .ok_or_else(|| runtime_error("create_secure_environment: missing base-name set"))?;
    let secureenv = values
        .pop()
        .ok_or_else(|| runtime_error("create_secure_environment: missing secureenv table"))?;
    if !matches!(secureenv, Val::Table(_)) || !matches!(base_names, Val::Table(_)) {
        return Err(runtime_error(
            "create_secure_environment: expected secureenv table and base-name set",
        ));
    }

    {
        let state = lua.state_mut();
        registry_set(state, "__secureenv", secureenv);
        registry_set(state, SECURE_ENV_BASE_NAMES_KEY, base_names);
    }
    LuaApiMut::set_global_val(lua, "__secureenv", secureenv)?;
    Ok(())
}

/// Give reads of absent secure globals to the report of missing names. The value stays nil.
/// Runs after the runtime bootstrap, which defines the logger.
pub fn log_secure_nil_reads(lua: &mut rilua::Lua) -> LuaResult<()> {
    lua.exec(LOG_SECURE_NIL_READS_LUA)
}

/// Create the temporary full-snapshot proxy used by the secure replays of Retail 12.1.5 and Forever
/// and generated chunks. Other profiles use `__secureenv` directly.
///
/// Non-control reads prefer live secureenv values. Names absent there retain
/// snapshot behavior; assignments publish to the strict secure environment.
// temporary: lt-635e. Retail 12.1.5 and Forever only; other profiles replay directly in
// secureenv, as on master (their native behavior is UNKNOWN).
pub fn create_secure_replay_environment(lua: &mut rilua::Lua) -> LuaResult<()> {
    if !crate::client_profile::has_secure_publication_table() {
        return Ok(());
    }
    if matches!(
        registry_get(lua.state_mut(), "__secureenv_replay"),
        Val::Table(_)
    ) {
        return Ok(());
    }

    let chunk = LuaApiMut::load(lua, CREATE_SECURE_REPLAY_ENV_LUA)?;
    let replay_env = lua
        .call_function(&chunk, &[])?
        .into_iter()
        .next()
        .ok_or_else(|| runtime_error("create_secure_replay_environment: missing return value"))?;
    let Val::Table(_) = replay_env else {
        return Err(runtime_error(
            "create_secure_replay_environment: expected replay table",
        ));
    };
    registry_set(lua.state_mut(), "__secureenv_replay", replay_env);
    Ok(())
}

/// Environment for secure replays and generated secure chunks: the lt-635e
/// replay proxy on Retail 12.1.5 and Forever, `__secureenv` itself elsewhere (master).
pub fn secure_replay_env_table(
    state: &mut LuaState,
) -> LuaResult<rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>> {
    if !crate::client_profile::has_secure_publication_table() {
        return secure_env_table(state);
    }
    match registry_get(state, "__secureenv_replay") {
        Val::Table(table_ref) => Ok(table_ref),
        _ => Err(runtime_error("secure replay environment not initialized")),
    }
}

/// Mark a secure replay function for its profile-selected environment:
/// Retail 12.1.5 uses the lt-635e proxy; other profiles use `__secureenv`.
// temporary: lt-635e
pub fn mark_secure_replay_state(state: &mut LuaState, func: &rilua::Function) -> LuaResult<()> {
    let replay_env_ref = secure_replay_env_table(state)?;
    let replay_env = rilua::Table::from_gc_ref(replay_env_ref);
    rilua::api::state_set_fenv(state, func, &replay_env)
}

/// Mark a compiled function as running under the secure environment.
///
/// Swaps the function's fenv to the registry-stored `__secureenv` table so
/// the closure and every inner closure it creates see `secureenv` as their
/// globals table. Matches Blizzard's `setfenv(chunk, secureenv)` step for
/// `[LoadIntoEnvironment secure]` files — caller never passes secureenv
/// explicitly; it's looked up via the registry.
pub fn mark_secure(lua: &mut rilua::Lua, func: &rilua::Function) -> LuaResult<()> {
    mark_secure_state(lua.state_mut(), func)
}

/// Register one flag-bearing native function. Flag 3 constructs a separate closure per table;
/// secure publication requires an existing table at the shared `__secureenv` registry key.
pub fn register_native_function_with_flags(
    lua: &mut rilua::Lua,
    name: &str,
    function: rilua::RustFn,
    flags: u8,
) -> LuaResult<()> {
    let (publish_global, publish_secure) = native_registration_destinations(flags);
    let state = lua.state_mut();
    let global_ref = state.global;
    if publish_global {
        table_set_rust_fn(state, global_ref, name, function)?;
        if publish_secure {
            if flags == 3 {
                register_flag3_handler_in_secure_environment(state, name, function)?;
            } else {
                let value = crate::lua_api::methods::table_get(state, Val::Table(global_ref), name);
                set_secure_env_value_if_present(state, name, value)?;
            }
        }
    } else if publish_secure && let Val::Table(secureenv_ref) = registry_get(state, "__secureenv") {
        table_set_rust_fn(state, secureenv_ref, name, function)?;
    }
    Ok(())
}

fn register_flag3_handler_in_secure_environment(
    state: &mut LuaState,
    name: &str,
    function: rilua::RustFn,
) -> LuaResult<()> {
    let Val::Table(secureenv_ref) = registry_get(state, "__secureenv") else {
        return Ok(());
    };
    table_set_rust_fn_unpaired(state, secureenv_ref, name, function)
}

/// Install a missing native function or publish the existing function value by its flags.
pub fn register_native_function_if_missing_with_flags(
    lua: &mut rilua::Lua,
    name: &str,
    function: rilua::RustFn,
    flags: u8,
) -> LuaResult<()> {
    match LuaApiMut::get_global_val(lua, name) {
        Val::Nil => register_native_function_with_flags(lua, name, function, flags),
        existing @ Val::Function(_) => publish_global_value_with_flags(lua, name, existing, flags),
        _ => Ok(()),
    }
}

fn publish_global_value_with_flags(
    lua: &mut rilua::Lua,
    name: &str,
    value: Val,
    flags: u8,
) -> LuaResult<()> {
    let (publish_global, publish_secure) = native_registration_destinations(flags);
    if publish_global {
        LuaApiMut::set_global_val(lua, name, value)?;
    }
    if publish_secure {
        set_secure_env_key_state(lua.state_mut(), name, value)?;
    }
    Ok(())
}

/// Register a native pair-list entry with no per-name flags.
pub fn register_pair_list_function(
    lua: &mut rilua::Lua,
    name: &str,
    function: rilua::RustFn,
) -> LuaResult<()> {
    register_rust_function_and_secure_copy(lua, name, function)
}

/// Publish a simulator-only helper to both environments. This is not a native
/// registration or evidence of a WoW global.
pub fn register_simulator_secure_helper(
    lua: &mut rilua::Lua,
    name: &str,
    function: rilua::RustFn,
) -> LuaResult<()> {
    register_rust_function_and_secure_copy(lua, name, function)
}

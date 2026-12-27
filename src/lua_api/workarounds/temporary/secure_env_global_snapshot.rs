//! temporary: master's shallow `_G` snapshot into `__secureenv` for profiles
//! without native secure-publication evidence.
//!
//! UNKNOWN: native secure publication for Mists, PTR, WoW Forever, Wrath, Era
//! and Anniversary. Only Retail 12.1.5.70688 has the verified fixed 39-name Evidence: pr46-49-decomp-answers.md, sections R88g.1, R88y.y1.
//! base plus the R88y publisher. Every other profile keeps master's behavior Evidence: pr46-49-decomp-answers.md, sections R88y.
//! (copy the `_G` pairs after protected-global wrapping, shallow-copy `Enum`,
//! log global nil reads), without the names of `ABSENT_FROM_SECUREENV`. Retire this
//! module per profile once that profile has native publication evidence and its own
//! publisher.

use crate::lua_api::methods::{call_function_state, create_table, table_set};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// Native `_G` names that native code does not set in the secure environment:
/// VERIFIED for PTR, Forever and Mists, INFERRED for Era and Anniversary, UNKNOWN for
/// Wrath (answer 374). `debug`, `io` and `os` exist only in the simulator.
///
/// Three names stay although the 39 native names do not have them:
/// - `print`: the stock secure `Blizzard_CatalogShop_Elements.lua:830,875` calls it.
/// - `issecurevalue`, `issecurevariable`: whether the later native API registration
///   adds them is UNKNOWN.
const ABSENT_FROM_SECUREENV: &[&str] = &[
    "_VERSION",
    "addframetext",
    "collectgarbage",
    "coroutine",
    "debug",
    "debuglocals",
    "debugstack",
    "difftime",
    "fastrandom",
    "gcinfo",
    "hooksecurefunc",
    "io",
    "loadstring",
    "loadstring_untainted",
    "newproxy",
    "os",
    "rawequal",
    "seterrorhandler",
    "strsplittable",
    "xpcall",
];

/// Library tables that the native constructor copies (answer 374 c).
const SEPARATE_LIBRARIES: &[&str] = &["bit", "math", "string", "table"];

const COPY_GLOBALS_INTO_SECUREENV_LUA: &str = r##"
    local absent, separate = ...
    local genv = _G
    local secureenv = rawget(genv, "__secureenv")
    if type(secureenv) ~= "table" then
        error("secure global snapshot requires initialized secureenv")
    end
    local logNilSymbolAccess = rawget(genv, "__wow_log_nil_symbol_access")
    local debugTable = rawget(genv, "debug")
    -- Only PTR has this table before the copy: c_tooltip_info_aura_instance::link_ptr_secure_table.
    local ownTooltipInfo = rawget(secureenv, "C_TooltipInfo")

    for key, value in pairs(genv) do
        if key ~= "__secureenv" and not absent[key]
                and not (key == "C_TooltipInfo" and ownTooltipInfo) then
            rawset(secureenv, key, value)
        end
    end
    for name in pairs(separate) do
        local library = {}
        for key, value in pairs(rawget(genv, name)) do
            library[key] = value
        end
        rawset(secureenv, name, library)
    end
    if type(rawget(genv, "Enum")) == "table" then
        local enumCopy = {}
        for key, value in pairs(rawget(genv, "Enum")) do
            enumCopy[key] = value
        end
        rawset(secureenv, "Enum", enumCopy)
    end
    rawset(secureenv, "_G", secureenv)

    local metatable = getmetatable(secureenv)
    metatable.__index = function(_, key)
        local isGlobalIndex = debugTable and debugTable.isglobalindex
        if type(isGlobalIndex) == "function" and isGlobalIndex()
                and type(logNilSymbolAccess) == "function" then
            logNilSymbolAccess("__secureenv", key)
        end
        return nil
    end
"##;

const REFRESH_MISSING_GLOBALS_IN_SECUREENV_LUA: &str = r##"
    local absent = ...
    local genv = _G
    local secureenv = rawget(genv, "__secureenv")
    if type(secureenv) ~= "table" then
        error("secure global snapshot requires initialized secureenv")
    end
    for key, value in pairs(genv) do
        if key ~= "__secureenv" and key ~= "Enum" and not absent[key]
                and rawget(secureenv, key) == nil then
            rawset(secureenv, key, value)
        end
    end
"##;

/// A Lua set of `names`; empty on Wrath, whose native lists are UNKNOWN.
fn native_name_set(state: &mut LuaState, names: &[&str]) -> LuaResult<Val> {
    let set = create_table(state);
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        for name in names {
            table_set(state, set, name, Val::Bool(true));
        }
    }
    Ok(set)
}

/// Add globals that appeared after startup to the snapshot-model secureenv.
/// This is INFERRED from the temporary snapshot model; native publication is unknown.
/// Retail 12.1.5 has no snapshot: its secureenv is the VERIFIED fixed base plus
/// the R88y publisher (R88g.1, R88y.y1), so copying `_G` there would leak
/// `debug`, `coroutine` and every ordinary-only global into secure code.
pub(crate) fn refresh_missing_globals_for_secure_addon(state: &mut LuaState) -> LuaResult<()> {
    let snapshot_profile = crate::client_profile::ACTIVE.shares_retail_12_api();
    if !snapshot_profile || crate::client_profile::is_active_retail_12_1_5() {
        return Ok(());
    }
    let chunk = LuaApiMut::load(state, REFRESH_MISSING_GLOBALS_IN_SECUREENV_LUA)?;
    let absent = native_name_set(state, ABSENT_FROM_SECUREENV)?;
    call_function_state(state, Val::Function(chunk.gc_ref()), &[absent])?;
    Ok(())
}

/// Copy the ordinary globals into secureenv unless the active profile has the
/// verified Retail 12.1.5 publication model. Evidence: pr46-49-decomp-answers.md, sections R88g.1, R88y.y1.
pub(crate) fn copy_globals_into_secureenv_without_publication_evidence(
    lua: &mut rilua::Lua,
) -> LuaResult<()> {
    if crate::client_profile::is_active_retail_12_1_5() {
        return Ok(());
    }
    let chunk = LuaApiMut::load(lua, COPY_GLOBALS_INTO_SECUREENV_LUA)?;
    let absent = native_name_set(lua.state_mut(), ABSENT_FROM_SECUREENV)?;
    let separate = native_name_set(lua.state_mut(), SEPARATE_LIBRARIES)?;
    lua.call_function(&chunk, &[absent, separate])?;
    Ok(())
}

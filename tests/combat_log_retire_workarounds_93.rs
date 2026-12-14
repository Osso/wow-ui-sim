#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-ptr"
))]

//! retire-workarounds-93: Retail/Forever combat-log `_state` and Internal
//! publication moves from the temporary Lua bootstrap to the Rust model in
//! `src/c_api/combat_log_history.rs`. See
//! docs/specs/combat-log-retire-workarounds-93.md.
//!
//! The original consumer is Blizzard_CombatLogProcessor (selected for
//! mainline); host history is supplied through A_Admin.SetCombatLogEntries,
//! the same host input the existing processor tests use. Each RED selector
//! below fails on base 664d87013b (Retail Internal member absent; Lua
//! fallback definitions still present on Retail/Forever) and passes at the
//! lane head. PTR keeps base publication: no Internal table is added there.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("lua env should initialize")
}

/// Is this Lua value a simulator-embedded Lua closure (source "=(string)")?
const IS_LUA_CLOSURE: &str = r#"
    local function isLuaClosure(value)
        return type(value) == "function"
            and debug.getinfo(value, "S").source == "=(string)"
    end
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn retail_internal_getter_shares_host_entries_and_empty_is_one_nil() {
    let env = env();
    env.exec(&format!(
        r#"
        {IS_LUA_CLOSURE}
        assert(type(C_CombatLogInternal) == "table", "Internal namespace missing")
        assert(type(C_CombatLogInternal.GetCurrentEventInfo) == "function",
            "Internal getter missing")
        assert(not isLuaClosure(C_CombatLogInternal.GetCurrentEventInfo),
            "Internal getter must be the Rust model, not a Lua fallback closure")
        assert(select("#", C_CombatLogInternal.GetCurrentEventInfo()) == 1
            and C_CombatLogInternal.GetCurrentEventInfo() == nil,
            "empty Internal current-event must be one nil")
        A_Admin.SetCombatLogEntries({{"SPELL_DAMAGE", 19750, 150}, {"SPELL_HEAL", 19750, 275}})
        local event, spell, amount = C_CombatLogInternal.GetCurrentEventInfo()
        assert(event == "SPELL_HEAL" and spell == 19750 and amount == 275,
            "Internal getter must return the newest host entry")
        local secure = __secureenv and __secureenv.C_CombatLogSecure or C_CombatLogSecure
        local seven = secure.GetCurrentEventInfo()
        assert(seven == "SPELL_HEAL", "secure getter must share the same cursor entry")
        C_CombatLog.ClearEntries()
        assert(C_CombatLogInternal.GetCurrentEventInfo() == nil,
            "cleared Internal getter must return nil")
        "#
    ))
    .expect("Internal getter contract should hold");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn state_table_is_rust_owned_with_forever_secure_alias_only() {
    let env = env();
    env.exec(&format!(
        r#"
        {IS_LUA_CLOSURE}
        assert(type(C_CombatLog._state) == "table", "_state table missing")
        assert(C_CombatLog._state.filterSettings == nil, "filterSettings starts absent")
        assert(rawget(_G, "__wow_combat_log_state") == nil,
            "Lua fixture state global must not be created on model profiles")
        local settings = {{ lane93 = true }}
        C_CombatLog.ApplyFilterSettings(settings)
        assert(C_CombatLog._state.filterSettings == settings,
            "ApplyFilterSettings must retain the supplied table by identity")
        if __secureenv and __secureenv.C_CombatLogSecure then
            assert(rawget(__secureenv.C_CombatLogSecure, "_state") == nil,
                "Retail secure _state must not be fabricated")
        else
            assert(C_CombatLogSecure._state == C_CombatLog._state,
                "Forever secure _state must alias the public table")
            assert(C_CombatLogSecure._state.filterSettings == settings,
                "Forever secure alias must observe the applied settings")
        end
        "#
    ))
    .expect("_state ownership contract should hold");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn no_lua_fallback_definitions_remain_on_model_profiles() {
    let env = env();
    env.exec(&format!(
        r#"
        {IS_LUA_CLOSURE}
        local publicMembers = {{
            "GetEntryCount", "GetCurrentEntryInfo", "ShouldShowCurrentEntry",
            "GetEntryRetentionTime", "AreFilteredEventsEnabled", "GetMessageLimit",
        }}
        for _, name in ipairs(publicMembers) do
            assert(type(C_CombatLog[name]) == "function",
                "public " .. name .. " must remain published by Rust")
            assert(not isLuaClosure(C_CombatLog[name]),
                "public " .. name .. " must not be a temporary Lua fallback")
        end
        local secure = __secureenv and __secureenv.C_CombatLogSecure or C_CombatLogSecure
        local secureMembers = {{
            "GetEntryCount", "GetCurrentEntryInfo", "GetCurrentEventInfo",
            "ShouldShowCurrentEntry", "SeekToNewestEntry", "SeekToPreviousEntry",
        }}
        for _, name in ipairs(secureMembers) do
            assert(type(secure[name]) == "function",
                "secure " .. name .. " must remain published by Rust")
            assert(not isLuaClosure(secure[name]),
                "secure " .. name .. " must not be a temporary Lua fallback")
        end
        "#
    ))
    .expect("model-profile publication should be Rust-only for retired fallbacks");
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_publication_stays_equal_to_base() {
    let env = env();
    env.exec(
        r#"
        assert(rawget(_G, "C_CombatLogInternal") == nil,
            "PTR must not gain the Internal namespace in this lane")
        assert(type(C_CombatLog.GetEntryCount) == "function"
            and type(C_CombatLog.GetCurrentEntryInfo) == "function"
            and type(C_CombatLog.GetCurrentEventInfo) == "function"
            and type(C_CombatLog.ShouldShowCurrentEntry) == "function",
            "PTR legacy public getters must stay published")
        assert(C_CombatLog.GetEntryCount() == 0 and C_CombatLog.GetCurrentEntryInfo() == 0,
            "PTR empty-history scalar fixture must stay unchanged")
        assert(type(C_CombatLog._state) == "table" and __wow_combat_log_state ~= nil,
            "PTR Lua-owned _state fixture must stay unchanged")
        "#,
    )
    .expect("PTR base publication should be preserved");
}

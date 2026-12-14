#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-ptr"
))]

//! retire-workarounds-93: on Retail/Forever the temporary Lua bootstrap no
//! longer fabricates `_state`/`filterSettings`, the `__wow_combat_log_state`
//! global, or dead history fallbacks behind the Rust model in
//! `src/c_api/combat_log_history.rs`. See
//! docs/specs/combat-log-retire-workarounds-93.md.
//!
//! Clean-room labels (Retail 70688 / Forever 70707): no native
//! `_state`/`filterSettings` field exists (VERIFIED-negative); no native
//! `C_CombatLogInternal` table exists (VERIFIED-negative) so its publication
//! stays exactly at base (Forever Rust only, never widened to Retail);
//! public and secure `GetCurrentEventInfo` are the same native function
//! (VERIFIED) with zero returns for tainted callers (VERIFIED); empty and
//! success arity are UNKNOWN and are not asserted here.
//!
//! RED on base 664d87013b: `rawget(C_CombatLog, "_state")` is a table, the
//! Forever secure alias exists, and `__wow_combat_log_state` exists. PTR is
//! a preservation selector (Lua fixture unchanged) and passes at base.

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
fn no_fabricated_state_fields_on_model_profiles() {
    let env = env();
    env.exec(
        r##"
        assert(rawget(C_CombatLog, "_state") == nil,
            "public _state must not be fabricated on model profiles")
        assert(rawget(_G, "__wow_combat_log_state") == nil,
            "Lua fixture state global must not exist on model profiles")
        if __secureenv and __secureenv.C_CombatLogSecure then
            assert(rawget(__secureenv.C_CombatLogSecure, "_state") == nil,
                "secure _state must not be fabricated")
        else
            assert(rawget(C_CombatLogSecure, "_state") == nil,
                "Forever secure _state must not be fabricated")
        end
        local settings = { lane93 = true }
        C_CombatLog.ApplyFilterSettings(settings)
        assert(select("#", C_CombatLog.ApplyFilterSettings(settings)) == 0,
            "ApplyFilterSettings returns no values")
        assert(rawget(C_CombatLog, "_state") == nil,
            "ApplyFilterSettings must not install a read-back field")
        "##,
    )
    .expect("no fabricated combat-log state fields should exist");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn public_and_secure_current_event_are_one_function() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetCombatLogEntries({{"SPELL_DAMAGE", 19750, 150}, {"SPELL_HEAL", 19750, 275}})
        local secure = __secureenv and __secureenv.C_CombatLogSecure or C_CombatLogSecure
        local seven = secure.GetCurrentEventInfo()
        assert(seven == "SPELL_HEAL", "secure getter must return the newest host entry")
        if C_CombatLog.GetCurrentEventInfo ~= nil then
            local eight = C_CombatLog.GetCurrentEventInfo()
            assert(eight == seven,
                "public and secure current-event getters must agree on the same entry")
        end
        "#,
    )
    .expect("current-event getters should agree on host entries");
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

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_internal_publication_stays_at_base() {
    // Base Forever publication only: the Rust Internal table/getter exist and
    // are not Lua closures. Entry-sharing through A_Admin host input is
    // already asserted in a bare environment by
    // public_and_secure_current_event_are_one_function and by
    // documented_getters_share_concrete_fixture_entries; this selector only
    // pins the Internal publication shape.
    let env = env();
    env.exec(
        r#"
        assert(type(C_CombatLogInternal) == "table"
            and type(C_CombatLogInternal.GetCurrentEventInfo) == "function",
            "Forever base Internal publication must be preserved")
        assert(debug.getinfo(C_CombatLogInternal.GetCurrentEventInfo, "S").source ~= "=(string)",
            "Forever Internal getter remains the Rust registration")
        "#,
    )
    .expect("Forever Internal base publication should be preserved");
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

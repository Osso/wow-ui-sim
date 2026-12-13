//! keep-models-86: three stub replacements with modeled contracts.
//!
//! 1. `C_Reincarnation` — Rust model (Retail + Forever). VERIFIED (R88ef):
//!    `StartReincarnation(guid, name, className, level)` copies the four
//!    fields into client state; the getter publishes GUID, name, class
//!    name and level in that order. Inactive getter shape, second-start
//!    stability and the Stop return are INFERRED.
//! 2. `GetScriptBucketThrottleLimits` — Rust global reading the modeled
//!    CVar storage. VERIFIED (R88bn): registered defaults 800/500/20000/1000.
//!    Identity of CVar values with the returned fields is INFERRED.
//! 3. `CreateAbbreviateConfig` — Rust userdata holding breakpoint rows;
//!    `options.config` feeds `AbbreviateNumbers`/`AbbreviateLargeNumbers`.
//!    Precedence config > breakpointData > locale is INFERRED.

#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

// ── 1. C_Reincarnation ─────────────────────────────────────────────────

/// Distinct fields round-trip in documented order; the producer is Rust
/// (embedded Lua reports source `=(string)`), not a Lua fallback.
#[test]
fn reincarnation_round_trips_distinct_character_fields() {
    let env = env();
    env.exec(
        r#"
        assert(debug.getinfo(C_Reincarnation.StartReincarnation, "S").source ~= "=(string)",
            "StartReincarnation must be the Rust producer")
        assert(select('#', C_Reincarnation.GetReincarnatingCharacter()) == 4)
        local guid, name, className, level = C_Reincarnation.GetReincarnatingCharacter()
        assert(guid == nil and name == nil and className == nil and level == nil)
        assert(C_Reincarnation.IsReincarnating() == false)
        C_Reincarnation.StartReincarnation("guid-ari-61", "Ari", "Paladin", 61)
        assert(select('#', C_Reincarnation.GetReincarnatingCharacter()) == 4)
        local guid2, name2, class2, level2 = C_Reincarnation.GetReincarnatingCharacter()
        assert(guid2 == "guid-ari-61" and name2 == "Ari" and class2 == "Paladin" and level2 == 61)
        assert(C_Reincarnation.IsReincarnating() == true)
        "#,
    )
    .unwrap();
}

/// A second start with different fields does not replace the active
/// character; stop clears activity and the next start takes new fields.
/// Distinct inputs reject constant and no-op producers.
#[test]
fn reincarnation_second_start_keeps_first_until_stop() {
    let env = env();
    env.exec(
        r#"
        C_Reincarnation.StartReincarnation("guid-first-10", "First", "Mage", 10)
        C_Reincarnation.StartReincarnation("guid-second-99", "Second", "Rogue", 99)
        local guid, name, className, level = C_Reincarnation.GetReincarnatingCharacter()
        assert(guid == "guid-first-10" and name == "First" and className == "Mage" and level == 10)
        assert(C_Reincarnation.StopReincarnation() == true)
        assert(C_Reincarnation.IsReincarnating() == false)
        local guid3 = C_Reincarnation.GetReincarnatingCharacter()
        assert(guid3 == nil)
        assert(C_Reincarnation.StopReincarnation() == false)
        C_Reincarnation.StartReincarnation("guid-third-33", "Third", "Druid", 33)
        local guid4, name4, class4, level4 = C_Reincarnation.GetReincarnatingCharacter()
        assert(guid4 == "guid-third-33" and name4 == "Third" and class4 == "Druid" and level4 == 33)
        "#,
    )
    .unwrap();
}

// ── 2. GetScriptBucketThrottleLimits ───────────────────────────────────

/// Defaults match the registered CVar values; mutating a CVar changes
/// the next result (rejects constant and zero-mock producers); results
/// are independent tables.
#[test]
#[cfg(feature = "retail-12-1-5")]
fn script_bucket_limits_follow_cvar_storage() {
    let env = env();
    env.exec(
        r#"
        assert(debug.getinfo(GetScriptBucketThrottleLimits, "S").source ~= "=(string)",
            "GetScriptBucketThrottleLimits must be the Rust producer")
        assert(select('#', GetScriptBucketThrottleLimits()) == 1)
        local limits = GetScriptBucketThrottleLimits()
        assert(limits.luaScriptBucketThrottleMaxMsPerSecondNormal == 800)
        assert(limits.luaScriptBucketThrottleMaxMsPerSecondRestricted == 500)
        assert(limits.luaScriptBucketThrottleMaxMsBurstNormal == 20000)
        assert(limits.luaScriptBucketThrottleMaxMsBurstRestricted == 1000)
        limits.luaScriptBucketThrottleMaxMsPerSecondNormal = 1
        assert(GetScriptBucketThrottleLimits().luaScriptBucketThrottleMaxMsPerSecondNormal == 800)
        SetCVar("luaScriptBucketThrottleMaxMsPerSecondNormal", "4321")
        SetCVar("luaScriptBucketThrottleMaxMsBurstRestricted", "77")
        local changed = GetScriptBucketThrottleLimits()
        assert(changed.luaScriptBucketThrottleMaxMsPerSecondNormal == 4321)
        assert(changed.luaScriptBucketThrottleMaxMsBurstRestricted == 77)
        assert(changed.luaScriptBucketThrottleMaxMsPerSecondRestricted == 500)
        assert(changed.luaScriptBucketThrottleMaxMsBurstNormal == 20000)
        "#,
    )
    .unwrap();
}

// ── 3. CreateAbbreviateConfig ──────────────────────────────────────────

/// The config is userdata with copy-in/copy-out breakpoint rows: mutating
/// the source table or a readback cannot change the stored rows, and
/// distinct inputs format distinctly through `options.config`.
#[test]
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn abbreviate_config_copies_rows_and_formats_through_options() {
    let env = env();
    env.exec(
        r#"
        assert(debug.getinfo(CreateAbbreviateConfig, "S").source ~= "=(string)",
            "CreateAbbreviateConfig must be the Rust producer")
        local rows = {
            { breakpoint = 100, abbreviation = "h", significandDivisor = 100,
              fractionDivisor = 1, abbreviationIsGlobal = false },
            { breakpoint = 1000, abbreviation = "z", significandDivisor = 1000,
              fractionDivisor = 1, abbreviationIsGlobal = false },
        }
        local config = CreateAbbreviateConfig(rows)
        assert(type(config) == "userdata")
        rows[1].abbreviation = "mutated"
        local stored = config:GetAbbreviateNumberData()
        assert(stored[1].abbreviation == "h" and stored[2].abbreviation == "z")
        stored[1].abbreviation = "mutated-again"
        assert(config:GetAbbreviateNumberData()[1].abbreviation == "h")
        assert(AbbreviateNumbers(512, { config = config }) == "5h")
        assert(AbbreviateNumbers(2500, { config = config }) == "2z")
        assert(AbbreviateNumbers(99, { config = config }) == "99")
        config:SetAbbreviateNumberData({
            { breakpoint = 10, abbreviation = "q", significandDivisor = 10,
              fractionDivisor = 1, abbreviationIsGlobal = false },
        })
        assert(AbbreviateNumbers(512, { config = config }) == "51q")
        "#,
    )
    .unwrap();
}

/// Two configs with different rows format the same number differently,
/// and an invalid replacement leaves the previous rows intact.
#[test]
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn abbreviate_configs_are_independent_and_set_is_atomic() {
    let env = env();
    env.exec(
        r#"
        local function make(suffix)
            return CreateAbbreviateConfig({
                { breakpoint = 100, abbreviation = suffix, significandDivisor = 100,
                  fractionDivisor = 1, abbreviationIsGlobal = false },
            })
        end
        local alpha, beta = make("a"), make("b")
        assert(AbbreviateNumbers(300, { config = alpha }) == "3a")
        assert(AbbreviateNumbers(300, { config = beta }) == "3b")
        assert(not pcall(function()
            alpha:SetAbbreviateNumberData({
                { breakpoint = 100, abbreviation = "x", significandDivisor = 3,
                  fractionDivisor = 1, abbreviationIsGlobal = false },
            })
        end))
        assert(AbbreviateNumbers(300, { config = alpha }) == "3a")
        assert(not pcall(function() return CreateAbbreviateConfig("not-a-table") end))
        "#,
    )
    .unwrap();
}

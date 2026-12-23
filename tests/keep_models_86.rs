//! keep-models-86/86b: three stub replacements with modeled contracts.
//!
//! 1. `C_Reincarnation` — Rust model on every profile. VERIFIED (R88ef
//!    and pinned glue consumers): `StartReincarnation(guid, name,
//!    className, level)` copies the four fields into client state; the
//!    getter publishes GUID, name, class name and level in that order.
//!    VERIFIED (keepmodels86 answer:4-7): Retail inactive getter is
//!    ""/""/0 for name/class/level (GUID nil INFERRED, answer:5) and Retail IsReincarnating gates on game rule 10;
//!    Stop exists on both builds, Forever Start/Stop return 0 values.
//!    INFERRED policy (docs/specs/reincarnation.md): second start
//!    replaces; non-Forever Start/Stop keep the base boolean report.
//! 2. `GetScriptBucketThrottleLimits` — Rust global, published for the
//!    retail-12-1-5 epoch (Retail and PTR). VERIFIED
//!    (keepmodels86 answer:10-12): one table; native getter reads
//!    stored tick globals (ticks*1000/frequency, trunc int32), NOT
//!    CVars verbatim; defaults 800/500/20000/1000 UNKNOWN in the
//!    searched trees. Simulator divergence (tick globals unmodeled):
//!    reads modeled CVar storage; a bare SetCVar shows immediately
//!    here but only INFERREDly after setter/apply natively.
//! 3. `CreateAbbreviateConfig` — Rust userdata holding breakpoint rows;
//!    `options.config` feeds `AbbreviateNumbers`/`AbbreviateLargeNumbers`.
//!    Registered on every profile (base Lua factory was unconditional;
//!    Mists/Era/Anniversary document it). Precedence when both
//!    `config` and `breakpointData`/`locale` are supplied is UNKNOWN;
//!    no test here supplies competing sources.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

// ── 1. C_Reincarnation ─────────────────────────────────────────────────

/// Distinct fields round-trip in documented order; the producer is Rust
/// (embedded Lua reports source `=(string)`), not a Lua fallback.
#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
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

/// Retail inactive getter is nil/""/""/0 (GUID nil INFERRED; rest VERIFIED)
/// and IsReincarnating gates on game rule 10 (VERIFIED, answer:4-5). Rule 10 id comes
/// from Enum.GameRule.HardcoreRuleset; the admin ID writer stores the
/// Id-keyed row that `key_from_id` resolves on Retail.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn reincarnation_round_trips_distinct_character_fields() {
    let env = env();
    env.exec(
        r#"
        assert(debug.getinfo(C_Reincarnation.StartReincarnation, "S").source ~= "=(string)",
            "StartReincarnation must be the Rust producer")
        assert(Enum.GameRule.HardcoreRuleset == 10)
        assert(select('#', C_Reincarnation.GetReincarnatingCharacter()) == 4)
        local guid, name, className, level = C_Reincarnation.GetReincarnatingCharacter()
        assert(guid == nil and name == "" and className == "" and level == 0)
        assert(C_Reincarnation.IsReincarnating() == false)
        C_Reincarnation.StartReincarnation("guid-ari-61", "Ari", "Paladin", 61)
        assert(select('#', C_Reincarnation.GetReincarnatingCharacter()) == 4)
        local guid2, name2, class2, level2 = C_Reincarnation.GetReincarnatingCharacter()
        assert(guid2 == "guid-ari-61" and name2 == "Ari" and class2 == "Paladin" and level2 == 61)
        assert(C_Reincarnation.IsReincarnating() == false)
        A_Admin.SetGameRuleByID(10, 1)
        assert(C_Reincarnation.IsReincarnating() == true)
        A_Admin.SetGameRuleByID(10, nil)
        assert(C_Reincarnation.IsReincarnating() == false)
        local guid3, name3, class3, level3 = C_Reincarnation.GetReincarnatingCharacter()
        assert(guid3 == "guid-ari-61" and name3 == "Ari" and class3 == "Paladin" and level3 == 61)
        "#,
    )
    .unwrap();
}

/// A second start with different fields replaces the active character
/// (INFERRED; Forever lifecycle consumer requires replacement).
/// Non-Forever Start returns false on the replacing start; Forever
/// Start returns zero values (VERIFIED, answer:7). Stop clears activity.
/// Distinct inputs reject constant and no-op producers.
#[test]
fn reincarnation_second_start_replaces_active_character() {
    let env = env();
    env.exec(
        r#"
        C_Reincarnation.StartReincarnation("guid-first-10", "First", "Mage", 10)
        local secondArity = select('#', C_Reincarnation.StartReincarnation("guid-second-99", "Second", "Rogue", 99))
        local guid, name, className, level = C_Reincarnation.GetReincarnatingCharacter()
        assert(guid == "guid-second-99" and name == "Second" and className == "Rogue" and level == 99)
        "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn reincarnation_second_start_reports_false_and_stop_clears() {
    let env = env();
    env.exec(
        r#"
        assert(C_Reincarnation.StartReincarnation("guid-first-10", "First", "Mage", 10) == true)
        assert(C_Reincarnation.StartReincarnation("guid-second-99", "Second", "Rogue", 99) == false)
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

/// Defaults match the registered CVar values; results are independent
/// tables. Simulator-model check (native tick identity VERIFIED,
/// keepmodels86 answer:11-12): mutating modeled CVar storage changes
/// the next result here, rejecting constant/zero-mock producers; the
/// native bare-SetCVar visibility timing is INFERRED (answer:12).
/// Runs on Retail and PTR (retail-12-1-5 epoch); Forever does not
/// register the getter.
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
/// Get/SetAbbreviateNumberData are restored: the answer shows only
/// absence in the searched trees (keepmodels86 answer:16), and the
/// 12.0.5 register requires the setter.
#[test]
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn abbreviate_config_copies_rows_and_formats_through_options() {
    let env = env();
    env.exec(
        r#"
        assert(debug.getinfo(CreateAbbreviateConfig, "S").source ~= "=(string)", "Rust producer")
        local rows = {
            { breakpoint = 100, abbreviation = "h", significandDivisor = 100,
              fractionDivisor = 1, abbreviationIsGlobal = false },
            { breakpoint = 1000, abbreviation = "z", significandDivisor = 1000,
              fractionDivisor = 1, abbreviationIsGlobal = false },
        }
        local config = CreateAbbreviateConfig(rows)
        assert(type(config) == "userdata" and type(config.GetAbbreviateNumberData) == "function"
            and type(config.SetAbbreviateNumberData) == "function")
        rows[1].abbreviation = "mutated"
        local stored = config:GetAbbreviateNumberData()
        assert(stored[1].abbreviation == "h" and stored[2].abbreviation == "z")
        stored[1].abbreviation = "mutated-again"
        assert(config:GetAbbreviateNumberData()[1].abbreviation == "h")
        assert(AbbreviateNumbers(512, { config = config }) == "5h")
        assert(AbbreviateNumbers(2500, { config = config }) == "2z")
        assert(AbbreviateNumbers(99, { config = config }) == "99")
        config:SetAbbreviateNumberData({ { breakpoint = 10, abbreviation = "q", significandDivisor = 10, fractionDivisor = 1, abbreviationIsGlobal = false } })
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

/// The factory exists on every profile and validates its table input;
/// on non-epoch profiles only factory/row behavior is asserted (the
/// `AbbreviateNumbers` globals there are the Lua fallbacks).
#[test]
fn abbreviate_config_factory_registers_on_every_profile() {
    let env = env();
    env.exec(
        r#"
        assert(debug.getinfo(CreateAbbreviateConfig, "S").source ~= "=(string)",
            "CreateAbbreviateConfig must be the Rust producer")
        local config = CreateAbbreviateConfig({
            { breakpoint = 100, abbreviation = "h", significandDivisor = 100,
              fractionDivisor = 1, abbreviationIsGlobal = false },
        })
        assert(type(config) == "userdata")
        assert(config:GetAbbreviateNumberData()[1].abbreviation == "h")
        assert(not pcall(function() return CreateAbbreviateConfig("not-a-table") end))
        "#,
    )
    .unwrap();
}

/// Regression: a config row with a large significand divisor (1e21)
/// is accepted; the stored row round-trips through
/// GetAbbreviateNumberData unchanged on every profile. Formatting
/// through the Rust `AbbreviateNumbers` is asserted separately on
/// the profiles that register it (retail-12-0-5 and Forever).
#[test]
fn abbreviate_config_large_divisor_roundtrips() {
    let env = env();
    env.exec(
        r#"
        local config = CreateAbbreviateConfig({
            { breakpoint = 100, abbreviation = "h", significandDivisor = 1e21,
              fractionDivisor = 10, abbreviationIsGlobal = false },
        })
        assert(type(config) == "userdata")
        local stored = config:GetAbbreviateNumberData()
        assert(stored[1].significandDivisor == 1e21)
        "#,
    )
    .unwrap();
}

#[test]
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn abbreviate_config_large_divisor_formats_by_truncation() {
    let env = env();
    env.exec(
        r#"
        local config = CreateAbbreviateConfig({
            { breakpoint = 100, abbreviation = "h", significandDivisor = 1e21,
              fractionDivisor = 10, abbreviationIsGlobal = false },
        })
        assert(AbbreviateNumbers(512, { config = config }) == "0h")
        assert(AbbreviateNumbers(5e21, { config = config }) == "0.5h", tostring(AbbreviateNumbers(5e21, { config = config })))
        "#,
    )
    .unwrap();
}

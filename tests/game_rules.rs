//! `C_GameRules` probes — SimState-backed round-trip.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

fn expected_default_glue_screen() -> Option<String> {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => None,
        _ => Some("CharacterSelect".into()),
    }
}

// Wrath stock does not use `IsHardcoreActive`, and the simulator does not give it there.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn game_rules_hardcore_flag_defaults_to_false() {
    let env = env();
    // WM80: Retail 70688 has no native IsHardcoreActive registration; PTR docs add the boolean API.
    if cfg!(feature = "profile-retail") {
        let absent: bool = env
            .eval("return rawget(C_GameRules, 'IsHardcoreActive') == nil and C_GameRules.IsHardcoreActive == nil")
            .unwrap();
        assert!(absent);
        return;
    }
    if cfg!(feature = "client-ptr") {
        // PTR Blizzard_APIDocumentationGenerated/GameRulesDocumentation.lua:276-281.
        let (result_type, count): (String, i64) = env
            .eval(
                "local value = C_GameRules.IsHardcoreActive(); return type(value), select('#', C_GameRules.IsHardcoreActive())",
            )
            .expect("PTR IsHardcoreActive query succeeds");
        assert_eq!((result_type.as_str(), count), ("boolean", 1));
        return;
    }
    let result: String = env
        .eval(
            r#"
            if type(C_GameRules.IsHardcoreActive) ~= "function" then
                return "missing_is_hardcore_active"
            end
            if C_GameRules.IsHardcoreActive() then
                return "hardcore_should_default_false"
            end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_hardcore_popup_uses_the_supplied_game_rule() {
    let active = load_hardcore_popup(true);
    assert_hardcore_rule_values(&active, true);
    let shown: bool = active
        .eval("local popup = StaticPopup_Show('HARDCORE_DEATH'); return popup ~= nil and popup:IsShown()")
        .unwrap();
    assert!(shown);

    let inactive = load_hardcore_popup(false);
    assert_hardcore_rule_values(&inactive, false);
    let defined: bool = inactive
        .eval("return StaticPopupDialogs.HARDCORE_DEATH ~= nil")
        .unwrap();
    assert!(!defined);
}

#[cfg(feature = "client-wowforever")]
fn load_hardcore_popup(hardcore: bool) -> WowLuaEnv {
    use crate::common::blizzard_addon_harness::{
        blizzard_ui_dir, load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
    };

    let ui_dir = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui_dir);
    let value = if hardcore { "1" } else { "0" };
    env.exec(&format!(
        "A_Admin.SetGameRule(Enum.GameRule.HardcoreRuleset, {value}); A_Admin.SetGameRule(22, 1)"
    ))
    .unwrap();
    let loaded =
        load_blizzard_addon_closure_into_env(&env, &ui_dir, &["Blizzard_StaticPopup_Game"], &[]);
    assert!(
        loaded
            .iter()
            .any(|addon| addon == "Blizzard_StaticPopup_Game")
    );
    env
}

#[cfg(feature = "client-wowforever")]
fn assert_hardcore_rule_values(env: &WowLuaEnv, active: bool) {
    let (is_active, value, self_found): (bool, f64, bool) = env
        .eval("return C_GameRules.IsGameRuleActive(Enum.GameRule.HardcoreRuleset), C_GameRules.GetGameRuleAsFloat(Enum.GameRule.HardcoreRuleset), C_GameRules.IsSelfFoundAllowed()")
        .unwrap();
    assert_eq!(is_active, active);
    assert_eq!(value, if active { 1.0 } else { 0.0 });
    assert!(self_found);
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_self_found_allowed_uses_rule_22_and_defaults_false() {
    let env = env();
    assert_eq!(query_self_found_allowed(&env), (false, 1));
    env.exec("A_Admin.SetGameRule(22, 0)").unwrap();
    assert_eq!(query_self_found_allowed(&env), (false, 1));
    env.exec("A_Admin.SetGameRule(22, 1)").unwrap();
    assert_eq!(query_self_found_allowed(&env), (true, 1));
}

/// VERIFIED on Retail and Forever, INFERRED elsewhere (item 73).
#[test]
fn game_rule_activity_needs_a_nonzero_value() {
    let env = env();
    let cases = [
        ("nil", false),
        ("0", false),
        ("-0.0", false),
        ("0 / 0", false),
        ("1", true),
        ("-1", true),
        ("0.5", true),
        ("true", true),
    ];
    for (value, expected) in cases {
        env.exec(&format!("A_Admin.SetGameRule('MicrobarScale', {value})"))
            .unwrap();
        let active: bool = env
            .eval("return C_GameRules.IsGameRuleActive(Enum.GameRule.MicrobarScale)")
            .unwrap();
        assert_eq!(active, expected, "{value}");
    }
}

/// VERIFIED on Retail and Forever, INFERRED elsewhere (item 73).
#[test]
fn game_rule_float_reads_only_integers_and_scales_them() {
    let env = env();
    let cases = [
        ("nil", "", 0.0),
        ("0", "", 0.0),
        ("125", "", 125.0),
        ("125", ", nil", 125.0),
        ("125", ", 2", 1.25),
        ("125", ", 2.9", 1.25),
        ("1.5", "", 0.0),
        ("true", "", 0.0),
        ("'80'", "", 0.0),
    ];
    for (value, places, expected) in cases {
        env.exec(&format!("A_Admin.SetGameRule('MicrobarScale', {value})"))
            .unwrap();
        let read =
            format!("return C_GameRules.GetGameRuleAsFloat(Enum.GameRule.MicrobarScale{places})");
        assert_eq!(env.eval::<f64>(&read).unwrap(), expected, "{value}{places}");
    }
    env.exec(
        r#"
        A_Admin.SetGameRule('MicrobarScale', 125)
        local rule = Enum.GameRule.MicrobarScale
        assert(C_GameRules.GetGameRuleAsFloat(rule, 4294967295) == 0)
        for _, places in ipairs({ -1, 4294967296, 0 / 0, math.huge }) do
            local ok, err = pcall(C_GameRules.GetGameRuleAsFloat, rule, places)
            assert(not ok, tostring(places))
            assert(err:find("bad argument #2", 1, true), err)
            assert(err:find("outside of expected range 0 to 4294967295", 1, true), err)
        end
        "#,
    )
    .unwrap();
}

/// VERIFIED (item 76). The Retail names of ids 15 and 38 do not exist on Forever.
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_game_rule_enum_has_the_native_names_and_values() {
    env()
        .exec(
            r#"
            local expected = {
                NoDebuffLimit = 1, ProfessionsPanelDisabled = 38, AeLootDisabled = 89,
                EnableAmmoSystem = 177, CraftFromBankRestricted = 211,
                TrackAchievementsDisabled = 228, RequirePvPFlagForPvPKillCredit = 255,
            }
            for name, id in pairs(expected) do
                assert(Enum.GameRule[name] == id, name)
            end
            assert(rawget(Enum.GameRule, "NoMultiboxing") == nil)
            assert(rawget(Enum.GameRule, "SpellbookPanelDisabled") == nil)
            local count = 0
            for _ in pairs(Enum.GameRule) do count = count + 1 end
            local meta = Enum.GameRuleMeta
            assert(count == 169 and meta.NumValues == 169, count)
            assert(meta.MinValue == 1 and meta.MaxValue == 255)

            A_Admin.SetGameRule("TrackAchievementsDisabled", true)
            assert(C_GameRules.IsGameRuleActive(Enum.GameRule.TrackAchievementsDisabled))
            assert(C_GameRules.IsGameRuleActive(228))
            assert(not C_GameRules.IsGameRuleActive(Enum.GameRule.ProfessionsPanelDisabled))
            "#,
        )
        .unwrap();
}

/// VERIFIED (item 76). Id 137 has another name on Forever and Retail.
#[cfg(feature = "client-ptr")]
#[test]
fn ptr_game_rule_enum_has_the_native_names_and_values() {
    env()
        .exec(
            r#"
            local expected = {
                NoDebuffLimit = 1, ProfessionsPanelDisabled = 38, TimerunningSeason = 137,
                ActionCombatSpellHitIndicationEnabled = 204, CraftFromBankRestricted = 211,
                RewardsShopFlags = 217, TrackAchievementsDisabled = 228,
                CharacterSelectMusicOverrideID = 268,
            }
            for name, id in pairs(expected) do
                assert(Enum.GameRule[name] == id, name)
                A_Admin.SetGameRule(name, true)
                assert(C_GameRules.IsGameRuleActive(id), name)
            end
            for _, name in ipairs({ "NoMultiboxing", "SpellbookPanelDisabled", "TimerunningAllowed" }) do
                assert(rawget(Enum.GameRule, name) == nil, name)
            end
            local count = 0
            for _ in pairs(Enum.GameRule) do count = count + 1 end
            local meta = Enum.GameRuleMeta
            assert(count == 210 and meta.NumValues == 210, count)
            assert(meta.MinValue == 1 and meta.MaxValue == 268)
            assert(not C_GameRules.IsGameRuleActive(Enum.GameRule.SecuredQuests))
            "#,
        )
        .unwrap();
}

/// VERIFIED (item 78 B), also the error texts.
#[cfg(feature = "client-ptr")]
#[test]
fn ptr_game_rule_queries_raise_for_rejected_rule_ids() {
    env()
        .exec(
            r#"
            local rejected = {
                0, -1, 15, 95, 267, 269, "MicrobarScale", {}, true, false, function() end,
            }
            for _, name in ipairs({ "IsGameRuleActive", "GetGameRuleAsFloat", "GetGameRuleAsFrameStrata" }) do
                local query = C_GameRules[name]
                local function assert_raises(text, ...)
                    local ok, err = pcall(query, ...)
                    assert(not ok, name)
                    assert(err:find(text, 1, true), err)
                end
                local bad_argument = "bad argument #1 to '" .. name .. "' (Usage: "
                assert_raises(bad_argument)
                assert_raises(bad_argument, nil)
                for _, value in ipairs(rejected) do
                    assert_raises(bad_argument, value)
                end
                assert_raises("integer overflow attempting to store 2147483648.000000", 2^31)
                assert_raises("integer overflow attempting to store -2147483649.000000", -2^31 - 1)
                assert_raises("integer overflow attempting to store", 0 / 0)
            end
            "#,
        )
        .unwrap();
}

/// VERIFIED (item 78 B): an accepted id without an entry, and numeric strings.
#[cfg(feature = "client-ptr")]
#[test]
fn ptr_game_rule_queries_accept_ids_without_an_entry_and_numeric_strings() {
    env()
        .exec(
            r#"
            for _, id in ipairs({ 1, 137, 268, "268" }) do
                assert(C_GameRules.IsGameRuleActive(id) == false, id)
                assert(C_GameRules.GetGameRuleAsFloat(id) == 0, id)
                assert(C_GameRules.GetGameRuleAsFrameStrata(id) == nil, id)
            end
            A_Admin.SetGameRule(268, 4)
            assert(C_GameRules.IsGameRuleActive("268"))
            assert(C_GameRules.GetGameRuleAsFloat("268") == 4)
            assert(C_GameRules.GetGameRuleAsFrameStrata("268") == "HIGH")
            "#,
        )
        .unwrap();
}

/// VERIFIED (item 73, addendum). The error text is INFERRED.
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_game_rule_queries_follow_the_accepted_rule_ids() {
    env()
        .exec(
            r#"
            for _, id in ipairs({ 1, 89, 112, 182, 255 }) do
                A_Admin.SetGameRule(id, nil)
                assert(C_GameRules.IsGameRuleActive(id) == false, id)
                assert(C_GameRules.GetGameRuleAsFloat(id) == 0, id)
                assert(C_GameRules.GetGameRuleAsFrameStrata(id) == nil, id)
                A_Admin.SetGameRule(id, 4)
                for _, form in ipairs({ id, id + 0.9, tostring(id) }) do
                    assert(C_GameRules.IsGameRuleActive(form), form)
                    assert(C_GameRules.GetGameRuleAsFloat(form) == 4, form)
                    assert(C_GameRules.GetGameRuleAsFrameStrata(form) == "HIGH", form)
                end
            end
            local names = { "IsGameRuleActive", "GetGameRuleAsFloat", "GetGameRuleAsFrameStrata" }
            local rejected = { 0, -1, 6, 15, 95, 254, 256, "MicrobarScale", {}, true }
            for _, name in ipairs(names) do
                assert(not pcall(C_GameRules[name]), name)
                local ok, err = pcall(C_GameRules[name], nil)
                assert(not ok, name)
                assert(err:find("bad argument #1 to '" .. name .. "'", 1, true), err)
                for _, id in ipairs(rejected) do
                    local ok, err = pcall(C_GameRules[name], id)
                    assert(not ok, name .. " " .. tostring(id))
                    assert(err:find("bad argument #1 to '" .. name .. "'", 1, true), err)
                end
            end
            "#,
        )
        .unwrap();
}

/// VERIFIED (item 73, addendum): the factor for eight places has the bits 0x322bcc79, so the
/// result is not exactly 1.
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_game_rule_float_uses_the_native_eight_place_factor() {
    let env = env();
    env.exec("A_Admin.SetGameRule('MicrobarScale', 100000000)")
        .unwrap();
    let value: f64 = env
        .eval("return C_GameRules.GetGameRuleAsFloat(Enum.GameRule.MicrobarScale, 8)")
        .unwrap();
    assert_eq!(value, f64::from(1e8_f32 * f32::from_bits(0x322b_cc79)));
    assert_ne!(value, 1.0);
}

/// VERIFIED (item 73), also that Retail rejects id 15, which its enum contains.
/// INFERRED (addendum): the rejection raises.
#[cfg(feature = "client-retail")]
#[test]
fn retail_game_rule_queries_convert_or_reject_the_rule_id() {
    env()
        .exec(
            r#"
            A_Admin.SetGameRule("CharacterlessLogin", 4)
            for _, id in ipairs({ 14, 14.9, "14" }) do
                assert(C_GameRules.IsGameRuleActive(id))
                assert(C_GameRules.GetGameRuleAsFloat(id) == 4)
                assert(C_GameRules.GetGameRuleAsFrameStrata(id) == "HIGH")
            end
            assert(not pcall(C_GameRules.IsGameRuleActive))
            assert(not pcall(C_GameRules.GetGameRuleAsFloat))
            local rejected = { "CharacterlessLogin", {}, true, 0, -1, 6, 15, 191, 2^31, 0 / 0 }
            for _, id in ipairs(rejected) do
                local text = tostring(id)
                assert(not pcall(C_GameRules.IsGameRuleActive, id), text)
                assert(not pcall(C_GameRules.GetGameRuleAsFloat, id), text)
                assert(not pcall(C_GameRules.GetGameRuleAsFrameStrata, id), text)
            end
            "#,
        )
        .unwrap();
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_game_rule_activity_uses_numeric_payload_truthiness() {
    let env = env();
    env.exec("A_Admin.SetGameRule(10, 0); A_Admin.SetGameRule(22, 0 / 0)")
        .unwrap();
    let zeros: (bool, bool, bool, bool) = env
        .eval("return C_GameRules.IsGameRuleActive(10), C_GameRules.IsHardcoreActive(), C_GameRules.IsGameRuleActive(22), C_GameRules.IsSelfFoundAllowed()")
        .unwrap();
    assert_eq!(zeros, (false, false, false, false));

    env.exec("A_Admin.SetGameRule(10, 0.5); A_Admin.SetGameRule(22, 1)")
        .unwrap();
    let nonzero: (bool, bool, bool, bool) = env
        .eval("return C_GameRules.IsGameRuleActive(10), C_GameRules.IsHardcoreActive(), C_GameRules.IsGameRuleActive(22), C_GameRules.IsSelfFoundAllowed()")
        .unwrap();
    assert_eq!(nonzero, (true, true, true, true));
}

#[cfg(feature = "client-wowforever")]
fn query_self_found_allowed(env: &WowLuaEnv) -> (bool, i64) {
    env.eval(
        r##"
        local function pack(...) return { n = select("#", ...), ... } end
        local result = pack(C_GameRules.IsSelfFoundAllowed())
        return result[1], result.n
        "##,
    )
    .unwrap()
}

#[test]
fn standard_mode_predicate_tracks_supplied_game_mode() {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};

    let env = env();
    if ACTIVE == ClientProfile::Wrath {
        assert!(
            env.eval::<bool>("return C_GameRules.IsStandard == nil")
                .unwrap()
        );
        return;
    }
    for (mode, expected) in [("Standard", true), ("Plunderstorm", false)] {
        env.exec(&format!("A_Admin.SetActiveGameMode(Enum.GameMode.{mode})"))
            .unwrap();
        let (actual, count): (bool, i64) = env
            .eval("return C_GameRules.IsStandard(), select('#', C_GameRules.IsStandard())")
            .unwrap();
        assert_eq!((actual, count), (expected, 1), "{mode}");
    }
}

#[test]
fn active_game_mode_matches_published_enum() {
    let env = env();
    let standard: bool = env
        .eval("return C_GameRules.GetActiveGameMode() == Enum.GameMode.Standard")
        .unwrap();
    env.exec("A_Admin.SetActiveGameMode(Enum.GameMode.Plunderstorm)")
        .unwrap();
    let plunderstorm: bool = env
        .eval("return C_GameRules.GetActiveGameMode() == Enum.GameMode.Plunderstorm and C_GameRules.IsPlunderstorm()")
        .unwrap();
    assert!(standard, "the default mode must be Enum.GameMode.Standard");
    assert!(
        plunderstorm,
        "the supplied mode must be Enum.GameMode.Plunderstorm"
    );
}

#[test]
fn defaults_no_rules_standard_mode_with_profile_glue_default() {
    let (active, f, plunder, mode, glue): (bool, f64, bool, i64, Option<String>) = env()
        .eval(
            r#"
            return C_GameRules.IsGameRuleActive(Enum.GameRule.MicrobarScale),
                   C_GameRules.GetGameRuleAsFloat(Enum.GameRule.MicrobarScale),
                   C_GameRules.IsPlunderstorm(),
                   C_GameRules.GetActiveGameMode(),
                   C_GameRules.GetGameModeGlueScreenName()
            "#,
        )
        .unwrap();
    assert!(!active);
    assert_eq!(f, 0.0);
    assert!(!plunder);
    assert_eq!(mode, 1);
    assert_eq!(glue, expected_default_glue_screen());
}

/// The report of a live client, 1.60.1.71619: one line per active rule, with the number that
/// `GetGameRuleAsFloat` gives.
#[cfg(feature = "client-wowforever")]
const LIVE_RULES: &str = include_str!("fixtures/forever_live_rules.txt");

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_starts_with_the_rules_of_a_live_realm() {
    let read = r#"
        local lines, count = {}, 0
        for name, id in pairs(Enum.GameRule) do
            count = count + 1
            local value = C_GameRules.GetGameRuleAsFloat(id)
            if C_GameRules.IsGameRuleActive(id) then
                table.insert(lines, { id, string.format("%d %s = %d", id, name, value) })
            else
                assert(value == 0, name)
            end
        end
        assert(count == 169, count)
        table.sort(lines, function(a, b) return a[1] < b[1] end)
        for index, line in ipairs(lines) do lines[index] = line[2] end
        return table.concat(lines, "\n")
    "#;
    let active: String = env().eval(read).unwrap();
    assert_eq!(LIVE_RULES.lines().count(), 41);
    assert_eq!(active, LIVE_RULES.trim_end());
}

#[cfg(feature = "client-wowforever")]
#[test]
fn a_forever_start_rule_can_be_removed_and_set_again() {
    env()
        .exec(
            r#"
            local rule = Enum.GameRule.EncounterJournalDisabled
            A_Admin.SetGameRule("EncounterJournalDisabled", false)
            assert(not C_GameRules.IsGameRuleActive(rule))
            A_Admin.SetGameRule("EncounterJournalDisabled", 1)
            assert(C_GameRules.IsGameRuleActive(rule))
            "#,
        )
        .unwrap();
}

#[test]
fn number_rule_round_trips_as_float() {
    let env = env();
    env.exec(r#"A_Admin.SetGameRule("MicrobarScale", 42)"#)
        .unwrap();
    let (active, f): (bool, f64) = env
        .eval(
            r#"
            return C_GameRules.IsGameRuleActive(Enum.GameRule.MicrobarScale),
                   C_GameRules.GetGameRuleAsFloat(Enum.GameRule.MicrobarScale)
            "#,
        )
        .unwrap();
    assert!(active);
    assert_eq!(f, 42.0);
}

#[test]
#[cfg(not(modern_retail_api))]
fn int_and_string_queries_read_absent_and_number_rules() {
    let env = env();
    env.exec(r#"A_Admin.SetGameRule("MicrobarScale", 42)"#)
        .unwrap();
    let (absent, absent_text, number, text): (i64, String, i64, String) = env
        .eval(
            r#"
            return C_GameRules.GetGameRuleAsInt("Anything"),
                   C_GameRules.GetGameRuleAsString("Anything"),
                   C_GameRules.GetGameRuleAsInt("MicrobarScale"),
                   C_GameRules.GetGameRuleAsString("MicrobarScale")
            "#,
        )
        .unwrap();
    assert_eq!((absent, absent_text.as_str()), (0, ""));
    assert_eq!((number, text.as_str()), (42, "42"));
}

#[test]
#[cfg(not(modern_retail_api))]
fn string_rule_parses_numeric_form_when_possible() {
    let env = env();
    env.exec(r#"A_Admin.SetGameRule("LEVEL_CAP", "80")"#)
        .unwrap();
    let (i, s): (i64, String) = env
        .eval(
            r#"
            return C_GameRules.GetGameRuleAsInt("LEVEL_CAP"),
                   C_GameRules.GetGameRuleAsString("LEVEL_CAP")
            "#,
        )
        .unwrap();
    assert_eq!(i, 80);
    assert_eq!(s, "80");
}

#[test]
#[cfg(not(modern_retail_api))]
fn non_numeric_string_keeps_string_form_and_reads_int_zero() {
    let env = env();
    env.exec(r#"A_Admin.SetGameRule("SEASON", "DragonFlight")"#)
        .unwrap();
    let (i, s): (i64, String) = env
        .eval(
            r#"
            return C_GameRules.GetGameRuleAsInt("SEASON"),
                   C_GameRules.GetGameRuleAsString("SEASON")
            "#,
        )
        .unwrap();
    assert_eq!(i, 0);
    assert_eq!(s, "DragonFlight");
}

#[test]
fn bool_true_is_active_false_removes() {
    let env = env();
    env.exec(r#"A_Admin.SetGameRule("MicrobarScale", true)"#)
        .unwrap();
    let active: bool = env
        .eval(r#"return C_GameRules.IsGameRuleActive(Enum.GameRule.MicrobarScale)"#)
        .unwrap();
    assert!(active);
    env.exec(r#"A_Admin.SetGameRule("MicrobarScale", false)"#)
        .unwrap();
    let active: bool = env
        .eval(r#"return C_GameRules.IsGameRuleActive(Enum.GameRule.MicrobarScale)"#)
        .unwrap();
    assert!(!active, "SetGameRule(name, false) removes the rule");
}

#[test]
fn nil_removes_rule() {
    let env = env();
    env.exec(r#"A_Admin.SetGameRule("MicrobarScale", 5)"#)
        .unwrap();
    env.exec(r#"A_Admin.SetGameRule("MicrobarScale", nil)"#)
        .unwrap();
    let active: bool = env
        .eval(r#"return C_GameRules.IsGameRuleActive(Enum.GameRule.MicrobarScale)"#)
        .unwrap();
    assert!(!active);
}

#[test]
fn set_active_game_mode_flips_is_plunderstorm() {
    let env = env();
    env.exec(r#"A_Admin.SetActiveGameMode(Enum.GameMode.Plunderstorm, "PlunderstormLogin")"#)
        .unwrap();
    let (mode, plunder, glue): (i64, bool, String) = env
        .eval(
            r#"
            return C_GameRules.GetActiveGameMode(),
                   C_GameRules.IsPlunderstorm(),
                   C_GameRules.GetGameModeGlueScreenName()
            "#,
        )
        .unwrap();
    assert_eq!(mode, 2);
    assert!(plunder);
    assert_eq!(glue, "PlunderstormLogin");
}

#[test]
fn set_active_game_mode_back_to_standard_resets_glue_default() {
    let env = env();
    env.exec(r#"A_Admin.SetActiveGameMode(Enum.GameMode.Plunderstorm, "PlunderstormLogin")"#)
        .unwrap();
    env.exec(r#"A_Admin.SetActiveGameMode(Enum.GameMode.Standard)"#)
        .unwrap();
    let (mode, plunder, glue): (i64, bool, Option<String>) = env
        .eval(
            r#"
            return C_GameRules.GetActiveGameMode(),
                   C_GameRules.IsPlunderstorm(),
                   C_GameRules.GetGameModeGlueScreenName()
            "#,
        )
        .unwrap();
    assert_eq!(mode, 1);
    assert!(!plunder);
    assert_eq!(
        glue,
        expected_default_glue_screen(),
        "omitting the screen preserves the profile's existing default"
    );
}

#[test]
fn multiple_rules_coexist() {
    let env = env();
    env.exec(r#"A_Admin.SetGameRule("MicrobarScale", 1)"#)
        .unwrap();
    env.exec(r#"A_Admin.SetGameRule("CharacterlessLogin", true)"#)
        .unwrap();
    let (a, c): (f64, bool) = env
        .eval(
            r#"
            return C_GameRules.GetGameRuleAsFloat(Enum.GameRule.MicrobarScale),
                   C_GameRules.IsGameRuleActive(Enum.GameRule.CharacterlessLogin)
            "#,
        )
        .unwrap();
    assert_eq!(a, 1.0);
    assert!(c);
}

#[test]
fn numeric_enum_game_rule_ids_resolve_to_rule_names() {
    let env = env();
    env.exec(r#"A_Admin.SetGameRule("ForcedPartyFrameScale", 125)"#)
        .unwrap();
    let (active, value): (bool, f64) = env
        .eval(
            r#"
            return C_GameRules.IsGameRuleActive(Enum.GameRule.ForcedPartyFrameScale),
                   C_GameRules.GetGameRuleAsFloat(Enum.GameRule.ForcedPartyFrameScale, 2)
            "#,
        )
        .unwrap();
    assert!(active, "Enum.GameRule id should resolve to the named rule");
    assert_eq!(value, 1.25);
}

#[test]
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn empty_host_glue_screen_is_nil_and_nonempty_name_is_preserved() {
    let env = env();
    env.state()
        .borrow_mut()
        .game_rules
        .display
        .rows
        .insert(2, Default::default());
    env.state()
        .borrow_mut()
        .game_rules
        .display
        .set_temporary_override(2);
    assert_eq!(
        env.eval::<Option<String>>("return C_GameRules.GetGameModeGlueScreenName()")
            .unwrap(),
        None
    );
    env.exec(r#"A_Admin.SetActiveGameMode(2, "plunderstorm")"#)
        .unwrap();
    assert_eq!(
        env.eval::<Option<String>>("return C_GameRules.GetGameModeGlueScreenName()")
            .unwrap(),
        Some("plunderstorm".into())
    );
    env.exec(r#"A_Admin.SetActiveGameMode(1, "")"#).unwrap();
    assert_eq!(
        env.eval::<Option<String>>("return C_GameRules.GetGameModeGlueScreenName()")
            .unwrap(),
        None
    );
}

#[test]
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
fn legacy_glue_screen_retains_state_and_ignores_r60_display_inputs() {
    use wow_ui_sim::c_api::game_mode_display::GameModeRow;
    use wow_ui_sim::screen::ScreenKind;

    let env = env();
    {
        let mut state = env.state().borrow_mut();
        assert_eq!(state.game_rules.glue_screen_name, "CharacterSelect");
        state.game_rules.glue_screen_name = "LegacyHostScreen".into();
        state.game_rules.display.rows.insert(
            7,
            GameModeRow {
                glue_screen_name: "R60HostScreen".into(),
                ..Default::default()
            },
        );
        state.game_rules.display.set_temporary_override(7);
        state.cvars.set_imported("currentGameMode", "7");
    }
    for screen in [ScreenKind::Login, ScreenKind::Game] {
        env.set_screen_mode(screen);
        assert_eq!(
            env.eval::<String>("return C_GameRules.GetGameModeGlueScreenName()")
                .unwrap(),
            "LegacyHostScreen"
        );
    }
    env.exec("A_Admin.SetActiveGameMode(2, 'LegacyAdminScreen')")
        .unwrap();
    assert_eq!(
        env.state().borrow().game_rules.glue_screen_name,
        "LegacyAdminScreen"
    );
    assert_eq!(
        env.state().borrow().game_rules.display.rows[&7].glue_screen_name,
        "R60HostScreen",
        "the legacy admin fixture must not rewrite R60 host rows"
    );
    for args in ["1", "1, nil", "1, ''"] {
        env.exec(&format!("A_Admin.SetActiveGameMode({args})"))
            .unwrap();
        assert_eq!(
            env.eval::<String>("return C_GameRules.GetGameModeGlueScreenName()")
                .unwrap(),
            "CharacterSelect"
        );
    }
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn characterless_login_drives_original_faction_gate(env: &WowLuaEnv) {
    env.exec(r#"
        A_Admin.SetCharacterlessLoginActive(false)
        assert(FriendsListUtil.GameStateUsesFactions())
        A_Admin.SetCharacterlessLoginActive(true)
        assert(not FriendsListUtil.GameStateUsesFactions())
    "#).unwrap();
}
}

#[cfg(feature = "client-wowforever")]
#[test]
fn shared_presentation_observations_registered_in_forever() {
    env().exec(r#"
        A_Admin.SetCharacterlessLoginActive(false)
        assert(not C_GameRules.IsCharacterlessLoginActive())
        A_Admin.SetCharacterlessLoginActive(true)
        assert(C_GameRules.IsCharacterlessLoginActive())
        A_Admin.SetSplashScreenObservation('{"canView":false}')
        assert(not C_SplashScreen.CanViewSplashScreen())
        A_Admin.SetSplashScreenObservation('{"canView":true}')
        assert(C_SplashScreen.CanViewSplashScreen())
        C_SplashScreen.AcknowledgeSplash()
        C_SplashScreen.SendSplashScreenCloseTelem()
        C_SplashScreen.SendSplashScreenActionLaunchedTelem()
        local activity=A_Admin.GetSplashScreenActivity()
        assert(activity.acknowledged==1 and activity.closed==1 and activity.actionLaunched==1)
        A_Admin.SetPartyPoseCatalog([[ [{"info":{"partyPoseID":1,"mapID":10,"victoryModelSceneID":0,"defeatModelSceneID":0,"victorySoundKitID":0,"defeatSoundKitID":0,"flags":0},"hasExtraAction":true},
            {"info":{"partyPoseID":2,"mapID":20,"victoryModelSceneID":0,"defeatModelSceneID":0,"victorySoundKitID":0,"defeatSoundKitID":0,"flags":0},"hasExtraAction":false}] ]])
        assert(C_PartyPose.GetPartyPoseInfoByID(1).mapID==10 and C_PartyPose.GetPartyPoseInfoByID(2).mapID==20)
        assert(C_PartyPose.GetPartyPoseInfoByMapID(10).partyPoseID==1 and C_PartyPose.GetPartyPoseInfoByMapID(20).partyPoseID==2)
        C_PartyPose.ExtraAction(1); C_PartyPose.ExtraAction(2)
        assert(C_PartyPose.HasExtraAction(1) and not C_PartyPose.HasExtraAction(2))
        assert(#A_Admin.GetPartyPoseExtraActionRequests()==1)
    "#).unwrap();
}

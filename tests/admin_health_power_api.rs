//! Tests for A_Admin health and power API.

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-retail")]
const ROGUE_CHARGED_POWER_CONSUMER: &str = r#"
    local bar = PlayerFrame.classPowerBar
    assert(bar and #bar.classResourceButtonTable >= 5, "Rogue combo point bar loaded")
    local points = bar.classResourceButtonTable
    A_Admin.SetUnitChargedPowerPoints("player", {2})
    local charged = GetUnitChargedPowerPoints("player")
    assert(#charged == 1 and charged[1] == 2)
    assert(points[2].isCharged and not points[3].isCharged)
    A_Admin.SetUnitChargedPowerPoints("player", {3, 5})
    charged = GetUnitChargedPowerPoints("player")
    assert(#charged == 2 and charged[1] == 3 and charged[2] == 5)
    assert(not points[2].isCharged and points[3].isCharged and points[5].isCharged)
    assert(not pcall(A_Admin.SetUnitChargedPowerPoints, "player", {[1]=2, [3]=5}))
"#;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn unit_vitals_resolve_present_target_focus_and_absent_tokens() {
    env()
        .eval::<()>(
            r#"
            A_Admin.SetPlayerHealth(710, 1000)
            A_Admin.SetPlayerPower(31, 100, 0)
            A_Admin.SetTarget("Target", 60, 1, true)
            A_Admin.SetTargetHealth(220, 400)
            A_Admin.SetTargetPower(17, 50, 1)
            A_Admin.SetFocus("Focus", 60, 1, true)
            A_Admin.SetFocusHealth(330, 600)
            A_Admin.SetFocusPower(28, 80, 2)
            local function vitals(unit, health, maximum, power, powerMax)
                assert(UnitHealth(unit) == health, unit .. " health")
                assert(UnitHealthMax(unit) == maximum, unit .. " health max")
                assert(UnitPower(unit) == power, unit .. " power")
                assert(UnitPowerMax(unit) == powerMax, unit .. " power max")
            end
            vitals("player", 710, 1000, 31, 100)
            vitals("target", 220, 400, 17, 50)
            vitals("focus", 330, 600, 28, 80)
            assert(math.abs(UnitHealthPercent("focus") - 55) < 0.000001, "focus health percent")
            assert(math.abs(UnitPowerPercent("focus") - 35) < 0.000001, "focus power percent")
            A_Admin.ClearTarget()
            for _, unit in ipairs({"target", "unknown-unit"}) do
                assert(not UnitExists(unit))
                vitals(unit, 0, 0, 0, 0)
                assert(UnitHealthPercent(unit) == 0, unit .. " health percent")
                assert(UnitPowerPercent(unit) == 0, unit .. " power percent")
                assert(UnitPower(unit, 9) == 0, unit .. " explicit power")
                assert(UnitPowerMax(unit, 9) == 0, unit .. " explicit power max")
            end
            "#,
        )
        .unwrap();
}

#[test]
fn unit_vitals_do_not_expose_targeting_only_seed() {
    env()
        .eval::<()>(
            r#"
            assert(not UnitExists("enemy1"))
            assert(UnitHealth("enemy1") == 0, "absent unit must not expose a targeting seed")
            assert(UnitHealthMax("enemy1") == 0)
            assert(UnitPower("enemy1") == 0)
            assert(UnitPowerMax("enemy1", 9) == 0)
            "#,
        )
        .unwrap();
}

/// The base mana of a level 60 mage in the table of the client.
const MAGE_MANA: i32 = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
    20_000
} else if cfg!(feature = "client-mists") {
    4_400
} else {
    1_213
};

const ACTIVE_PARTY_VITALS: &str = r#"
    A_Admin.SetPlayerHealth(710, 1000)
    A_Admin.SetPartySize(1)
    local mageClassID = 8
    A_Admin.SetPartyMember(1, "Member", mageClassID, 60)
    A_Admin.SetPartyMemberHealth(1, 123, 456)
    assert(UnitExists("party1"), "party exists")
    assert(UnitHealth("party1") == 123, "party health")
    assert(UnitHealthMax("party1") == 456, "party health max")
    assert(UnitPowerType("party1") == Enum.PowerType.Mana, "party resource type")
    assert(UnitPower("party1") == MAGE_MANA, "party power")
    assert(UnitPowerMax("party1") == MAGE_MANA, "party power max")
    assert(not UnitExists("raid1"), "raid token absent in party")
    assert(UnitHealth("raid1") == 0, "raid token has no health in party")
    assert(UnitPowerMax("raid1") == 0, "raid token has no power max in party")
    A_Admin.SetPartySize(6)
    assert(UnitExists("raid1") and UnitExists("raid2"), "raid exists")
    assert(UnitHealth("raid1") == 710, "raid player health")
    assert(UnitPowerMax("raid1") == UnitPowerMax("player"), "raid player power max")
    assert(UnitHealth("raid2") == 123, "raid peer health")
    assert(UnitPowerMax("raid2") == MAGE_MANA, "raid peer power max")
    A_Admin.SetPartySize(0)
    assert(not UnitExists("party1"), "party absent")
    assert(not UnitExists("raid1") and not UnitExists("raid2"), "raid absent")
    assert(UnitHealth("party1") == 0, "party absent health")
    assert(UnitHealth("raid1") == 0 and UnitHealth("raid2") == 0, "raid absent health")
    assert(UnitPowerMax("party1") == 0, "party absent power max")
"#;

#[test]
fn unit_vitals_only_use_active_party_members() {
    let env = env();
    env.exec(&format!("MAGE_MANA = {MAGE_MANA}")).unwrap();
    env.eval::<()>(ACTIVE_PARTY_VITALS).unwrap();
}

// ============================================================================
// SetPlayerHealth
// ============================================================================

#[test]
fn test_set_player_health_current() {
    let env = env();
    let hp: i32 = env
        .eval(
            r#"
            A_Admin.SetPlayerHealth(5000, 10000)
            return UnitHealth("player")
            "#,
        )
        .unwrap();
    assert_eq!(hp, 5000);
}

#[test]
fn test_set_player_health_max() {
    let env = env();
    let hp_max: i32 = env
        .eval(
            r#"
            A_Admin.SetPlayerHealth(5000, 10000)
            return UnitHealthMax("player")
            "#,
        )
        .unwrap();
    assert_eq!(hp_max, 10000);
}

#[test]
fn test_set_player_health_both_values() {
    let env = env();
    let (cur, max): (i32, i32) = env
        .eval(
            r#"
            A_Admin.SetPlayerHealth(75000, 200000)
            return UnitHealth("player"), UnitHealthMax("player")
            "#,
        )
        .unwrap();
    assert_eq!(cur, 75000);
    assert_eq!(max, 200000);
}

#[test]
fn unit_health_percent_uses_player_health_values() {
    let env = env();
    let percent: f64 = env
        .eval(
            r#"
            A_Admin.SetPlayerHealth(5000, 20000)
            return UnitHealthPercent("player")
            "#,
        )
        .unwrap();
    assert_eq!(percent, 25.0);
}

#[cfg(not(any(feature = "retail-12-0-0", feature = "client-wowforever")))]
#[test]
fn unit_health_percent_ignores_legacy_truthy_curve_argument() {
    let env = env();
    let percent: f64 = env
        .eval(
            r#"
            A_Admin.SetPlayerHealth(12345, 100000)
            return UnitHealthPercent("player", true, true)
            "#,
        )
        .unwrap();
    assert_eq!(percent, 12.345);
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn unit_health_percent_rejects_invalid_curves() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetPlayerHealth(12345, 100000)
        for _, curve in ipairs({true, false, 17, {}}) do
            local ok, message = pcall(UnitHealthPercent, 'player', false, curve)
            assert(not ok, 'invalid curve must fail')
            assert(string.find(message, 'expected LuaCurveObjectBase', 1, true))
        end
        "#,
    )
    .expect("invalid supplied curves are rejected");
}

#[test]
fn unit_detailed_heal_prediction_populates_calculator() {
    let env = env();
    let (
        return_count,
        health,
        health_max,
        damage_absorbs,
        heal_absorbs,
        heals,
        healer_heals,
        incoming_amount,
        incoming_from_healer,
        incoming_from_others,
        incoming_clamped,
        current_health,
        maximum_health,
        has_secret_values,
    ): (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, bool, i32, i32, bool) = env
        .eval(
            r##"
            A_Admin.SetPlayerHealth(75000, 200000)
            local calculator = CreateUnitHealPredictionCalculator()
            local returnCount = select("#", UnitGetDetailedHealPrediction("player", nil, calculator))
            local predicted = calculator:GetPredictedValues()
            local amount, fromHealer, fromOthers, clamped = calculator:GetIncomingHeals()
            return returnCount,
                   predicted.health,
                   predicted.healthMax,
                   predicted.totalDamageAbsorbs,
                   predicted.totalHealAbsorbs,
                   predicted.totalIncomingHeals,
                   predicted.totalIncomingHealsFromHealer,
                   amount,
                   fromHealer,
                   fromOthers,
                   clamped,
                   calculator:GetCurrentHealth(),
                   calculator:GetMaximumHealth(),
                   calculator:HasSecretValues()
        "##,
        )
        .unwrap();
    assert_eq!(return_count, 0);
    assert_eq!(health, 75000);
    assert_eq!(health_max, 200000);
    assert_eq!(damage_absorbs, 0);
    assert_eq!(heal_absorbs, 0);
    assert_eq!(heals, 0);
    assert_eq!(healer_heals, 0);
    assert_eq!(incoming_amount, 0);
    assert_eq!(incoming_from_healer, 0);
    assert_eq!(incoming_from_others, 0);
    assert!(!incoming_clamped);
    assert_eq!(current_health, 75000);
    assert_eq!(maximum_health, 200000);
    assert_eq!(has_secret_values, cfg!(unit_secrecy_api));
}

#[test]
fn test_set_player_health_full() {
    let env = env();
    let (cur, max): (i32, i32) = env
        .eval(
            r#"
            A_Admin.SetPlayerHealth(100000, 100000)
            return UnitHealth("player"), UnitHealthMax("player")
            "#,
        )
        .unwrap();
    assert_eq!(cur, 100000);
    assert_eq!(max, 100000);
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
#[test]
fn unit_health_missing_player_tracks_health_without_mutation() {
    env()
        .eval::<()>(
            r##"
            local function check(current, maximum, expected)
                A_Admin.SetPlayerHealth(current, maximum)
                assert(UnitHealth("player") == current)
                assert(UnitHealthMax("player") == maximum)
                local missing = UnitHealthMissing("player", false)
                assert(type(missing) == "number", "missing health must be numeric")
                assert(missing == expected, "unexpected player missing health")
                assert(select("#", UnitHealthMissing("player", false)) == 1)
                assert(UnitHealth("player") == current, "query changed current health")
                assert(UnitHealthMax("player") == maximum, "query changed maximum health")
            end
            check(10000, 10000, 0)
            check(3500, 10000, 6500)
            check(7200, 12000, 4800)
            "##,
        )
        .unwrap();
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
#[test]
fn unit_health_missing_target_tracks_health_without_mutation() {
    env()
        .eval::<()>(
            r##"
            A_Admin.SetTarget("Boss", 63, 1, true)
            local function check(current, maximum, expected)
                A_Admin.SetTargetHealth(current, maximum)
                assert(UnitHealth("target") == current)
                assert(UnitHealthMax("target") == maximum)
                local missing = UnitHealthMissing("target", false)
                assert(type(missing) == "number", "missing health must be numeric")
                assert(missing == expected, "unexpected target missing health")
                assert(select("#", UnitHealthMissing("target", false)) == 1)
                assert(UnitHealth("target") == current, "query changed current health")
                assert(UnitHealthMax("target") == maximum, "query changed maximum health")
            end
            check(80000, 80000, 0)
            check(27500, 80000, 52500)
            check(61000, 95000, 34000)
            "##,
        )
        .unwrap();
}

// ============================================================================
// SetPlayerPower
// ============================================================================

#[test]
fn test_set_player_power_current() {
    let env = env();
    let power: i32 = env
        .eval(
            r#"
            A_Admin.SetPlayerPower(500, 1000, 0)
            return UnitPower("player", 0)
            "#,
        )
        .unwrap();
    assert_eq!(power, 500);
}

#[test]
fn unit_power_bar_id_defaults_to_zero() {
    let env = env();
    let power_bar_id: i32 = env.eval(r#"return UnitPowerBarID("player")"#).unwrap();
    assert_eq!(power_bar_id, 0);
}

#[test]
fn test_set_player_power_max() {
    let env = env();
    let power_max: i32 = env
        .eval(
            r#"
            A_Admin.SetPlayerPower(500, 1000, 0)
            return UnitPowerMax("player", 0)
            "#,
        )
        .unwrap();
    assert_eq!(power_max, 1000);
}

#[test]
fn test_set_player_power_both_values() {
    let env = env();
    let (cur, max): (i32, i32) = env
        .eval(
            r#"
            A_Admin.SetPlayerPower(30000, 80000, 0)
            return UnitPower("player"), UnitPowerMax("player")
            "#,
        )
        .unwrap();
    assert_eq!(cur, 30000);
    assert_eq!(max, 80000);
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
#[test]
fn unit_power_missing_player_primary_tracks_pool_without_mutation() {
    env()
        .eval::<()>(
            r##"
            local function check(current, maximum, expected)
                A_Admin.SetPlayerPower(current, maximum, 0)
                assert(UnitPower("player") == current)
                assert(UnitPowerMax("player") == maximum)
                local missing = UnitPowerMissing("player", nil, false)
                assert(type(missing) == "number")
                assert(missing == expected, "unexpected player missing power")
                assert(select("#", UnitPowerMissing("player", nil, false)) == 1)
                assert(UnitPowerMissing("player", 0, false) == expected)
                assert(UnitPower("player") == current, "query changed current power")
                assert(UnitPowerMax("player") == maximum, "query changed maximum power")
            end
            check(3000, 8000, 5000)
            check(6000, 8000, 2000)
            check(6000, 10000, 4000)
            check(10000, 10000, 0)
            "##,
        )
        .unwrap();
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
#[test]
fn unit_power_missing_target_primary_tracks_pool_without_mutation() {
    env()
        .eval::<()>(
            r##"
            A_Admin.SetTarget("Power Dummy", 63, 1, true)
            local function check(current, maximum, expected)
                A_Admin.SetTargetPower(current, maximum, 0)
                assert(UnitPower("target") == current)
                assert(UnitPowerMax("target") == maximum)
                local missing = UnitPowerMissing("target", nil, false)
                assert(type(missing) == "number")
                assert(missing == expected, "unexpected target missing power")
                assert(select("#", UnitPowerMissing("target", nil, false)) == 1)
                assert(UnitPowerMissing("target", 0, false) == expected)
                assert(UnitPower("target") == current, "query changed current power")
                assert(UnitPowerMax("target") == maximum, "query changed maximum power")
            end
            check(1200, 5000, 3800)
            check(3500, 5000, 1500)
            check(3500, 7000, 3500)
            check(7000, 7000, 0)
            "##,
        )
        .unwrap();
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
#[test]
fn unit_power_missing_player_secondary_preserves_primary_pool() {
    env()
        .eval::<()>(
            r##"
            A_Admin.SetPlayerPower(42000, 90000, 0)
            local function check(current, maximum, expected)
                A_Admin.SetPlayerPower(current, maximum, 9)
                assert(UnitPower("player", 9) == current)
                assert(UnitPowerMax("player", 9) == maximum)
                local missing = UnitPowerMissing("player", 9, false)
                assert(type(missing) == "number")
                assert(missing == expected, "unexpected secondary missing power")
                assert(select("#", UnitPowerMissing("player", 9, false)) == 1)
                assert(UnitPower("player", 9) == current, "query changed secondary power")
                assert(UnitPowerMax("player", 9) == maximum, "query changed secondary maximum")
                assert(UnitPower("player") == 42000, "query changed primary power")
                assert(UnitPowerMax("player") == 90000, "query changed primary maximum")
                assert(UnitPowerType("player") == 0, "query changed primary power type")
            end
            check(2, 5, 3)
            check(4, 5, 1)
            check(4, 6, 2)
            check(6, 6, 0)
            "##,
        )
        .unwrap();
}

#[test]
fn unit_power_percent_uses_current_over_max_power() {
    let env = env();
    let (default_percent, updated_percent): (f64, f64) = env
        .eval(
            r#"
            local defaultPercent = UnitPowerPercent("player", 0, true, nil)
            A_Admin.SetPlayerPower(300, 1000, 0)
            return defaultPercent, UnitPowerPercent("player", 0, true, nil)
            "#,
        )
        .unwrap();
    assert_eq!(default_percent, 100.0);
    assert_eq!(updated_percent, 30.0);
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn unit_power_percent_supplied_scalar_curve_tracks_live_primary_power() {
    env()
        .exec(
            r#"
        local function one_result(...)
            assert(select('#', ...) == 1, 'power percentage returns one result')
            return ...
        end
        -- The 0..100 input scale is simulator policy, not native evidence.
        local curve = C_CurveUtil.CreateCurve()
        curve:AddPoint(0, 7)
        curve:AddPoint(25, 80)
        curve:AddPoint(100, 20)
        A_Admin.SetPlayerPower(5000, 20000, 0)
        assert(one_result(UnitPowerPercent('player', 0, false, curve)) == 80,
            '25 percent must evaluate the supplied scalar curve to 80')
        A_Admin.SetPlayerPower(12500, 20000, 0)
        assert(one_result(UnitPowerPercent('player', nil, false, curve)) == 50,
            '62.5 percent must interpolate the supplied scalar curve to 50')
        A_Admin.SetPlayerPower(20000, 20000, 0)
        assert(one_result(UnitPowerPercent('player', 0, false, curve)) == 20)
    "#,
        )
        .expect("supplied scalar curve evaluates live primary power percentage");
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn unit_power_percent_supplied_color_curve_tracks_live_power() {
    env()
        .exec(
            r#"
        local function one_result(...)
            assert(select('#', ...) == 1, 'power percentage returns one result')
            return ...
        end
        -- The 0..100 input scale is simulator policy, not native evidence.
        local curve = C_CurveUtil.CreateColorCurve()
        curve:AddPoint(0, { r = 1, g = 0, b = 0, a = 1 })
        curve:AddPoint(25, { r = 0, g = 1, b = 0.5, a = 0.5 })
        curve:AddPoint(100, { r = 1, g = 0, b = 1, a = 1 })
        A_Admin.SetPlayerPower(5000, 20000, 0)
        local color = one_result(UnitPowerPercent('player', 0, false, curve))
        assert(type(color) == 'table', 'supplied color curve must return a color')
        assert(color.r == 0 and color.g == 1 and color.b == 0.5 and color.a == 0.5)
        A_Admin.SetPlayerPower(12500, 20000, 0)
        color = one_result(UnitPowerPercent('player', 0, false, curve))
        assert(color.r == 0.5 and color.g == 0.5 and color.b == 0.75 and color.a == 0.75)
    "#,
        )
        .expect("supplied color curve evaluates live power percentage");
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn unit_power_percent_supplied_curve_selects_secondary_player_power() {
    env()
        .exec(
            r#"
        -- The 0..100 input scale is simulator policy, not native evidence.
        local curve = C_CurveUtil.CreateCurve()
        curve:AddPoint(0, 100)
        curve:AddPoint(100, 0)
        A_Admin.SetPlayerPower(2500, 10000, 0)
        A_Admin.SetPlayerPower(2, 5, 9)
        assert(UnitPowerPercent('player', 9, false, curve) == 60,
            'secondary 40 percent must evaluate to 60, not use primary power')
        A_Admin.SetPlayerPower(4, 5, 9)
        assert(UnitPowerPercent('player', 9, false, curve) == 20)
        assert(UnitPowerPercent('player', 0, false, curve) == 75)
        assert(UnitPower('player') == 2500 and UnitPowerMax('player') == 10000)
        assert(UnitPower('player', 9) == 4 and UnitPowerMax('player', 9) == 5)
        assert(UnitPowerType('player') == 0)
        assert(select('#', UnitPowerPercent('player', 9, false, curve)) == 1)
    "#,
        )
        .expect("supplied curve uses selected secondary pool without changing primary power");
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn unit_power_percent_supplied_nil_preserves_uncurved_queries() {
    env()
        .exec(
            r#"
        local function one_result(...)
            assert(select('#', ...) == 1, 'power percentage returns one result')
            return ...
        end
        A_Admin.SetPlayerPower(5000, 20000, 0)
        assert(one_result(UnitPowerPercent('player')) == 25)
        assert(one_result(UnitPowerPercent('player', 0, false, nil)) == 25)
        A_Admin.SetPlayerPower(12500, 20000, 0)
        assert(one_result(UnitPowerPercent('player')) == 62.5)
        assert(one_result(UnitPowerPercent('player', 0, false, nil)) == 62.5)
    "#,
        )
        .expect("nil and omitted curves preserve ordinary numeric power queries");
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn unit_power_percent_supplied_invalid_curves_are_rejected() {
    env()
        .exec(
            r#"
        A_Admin.SetPlayerPower(5000, 20000, 0)
        for _, curve in ipairs({true, false, 17, {}}) do
            local ok, message = pcall(UnitPowerPercent, 'player', 0, false, curve)
            assert(not ok, 'invalid curve must fail')
            assert(string.find(message, 'expected LuaCurveObjectBase', 1, true))
        end
    "#,
        )
        .expect("invalid supplied power curves are rejected");
}

#[test]
fn test_set_player_power_type_changes() {
    let env = env();
    let power_type: i32 = env
        .eval(
            r#"
            A_Admin.SetPlayerPower(100, 100, 1)
            local pt, name = UnitPowerType("player")
            return pt
            "#,
        )
        .unwrap();
    assert_eq!(power_type, 1);
}

#[test]
fn test_set_player_power_without_type_keeps_existing() {
    let env = env();
    // SetPlayerPower with nil power_type should not change the power type
    let power: i32 = env
        .eval(
            r#"
            A_Admin.SetPlayerPower(42000, 90000)
            return UnitPower("player")
            "#,
        )
        .unwrap();
    assert_eq!(power, 42000);
}

#[test]
fn test_set_player_holy_power_uses_separate_pool() {
    let env = env();
    let (mana, mana_max, holy, holy_max, power_type): (i32, i32, i32, i32, i32) = env
        .eval(
            r#"
            A_Admin.SetPlayerPower(42000, 90000, 0)
            A_Admin.SetPlayerPower(3, 5, 9)
            local pt = select(1, UnitPowerType("player"))
            return UnitPower("player"), UnitPowerMax("player"), UnitPower("player", 9), UnitPowerMax("player", 9), pt
            "#,
        )
        .unwrap();
    assert_eq!(mana, 42000);
    assert_eq!(mana_max, 90000);
    assert_eq!(holy, 3);
    assert_eq!(holy_max, 5);
    assert_eq!(power_type, 0);
}

// ============================================================================
// SetTargetHealth
// ============================================================================

#[test]
fn test_set_target_health_requires_target_first() {
    let env = env();
    let hp: i32 = env
        .eval(
            r#"
            A_Admin.SetTarget("Boss", 63, 1, true)
            A_Admin.SetTargetHealth(50000, 100000)
            return UnitHealth("target")
            "#,
        )
        .unwrap();
    assert_eq!(hp, 50000);
}

#[test]
fn test_set_target_health_max() {
    let env = env();
    let hp_max: i32 = env
        .eval(
            r#"
            A_Admin.SetTarget("Boss", 63, 1, true)
            A_Admin.SetTargetHealth(50000, 100000)
            return UnitHealthMax("target")
            "#,
        )
        .unwrap();
    assert_eq!(hp_max, 100000);
}

#[test]
fn test_set_target_health_silently_ignored_without_target() {
    let env = env();
    // Without a target, SetTargetHealth should not crash
    let ok: bool = env
        .eval(
            r#"
            A_Admin.SetTargetHealth(50000, 100000)
            return true
            "#,
        )
        .unwrap();
    assert!(ok);
}

#[test]
fn test_set_target_health_default_before_set() {
    let env = env();
    let hp: i32 = env
        .eval(
            r#"
            A_Admin.SetTarget("Miniboss", 20, 4, true)
            return UnitHealth("target")
            "#,
        )
        .unwrap();
    // Default health for new target is 100_000
    assert_eq!(hp, 100_000);
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn unit_health_percent_supplied_scalar_curve_tracks_live_health() {
    let env = env();
    env.exec(
        r#"
        local function one_result(...)
            assert(select('#', ...) == 1, 'health percentage returns one result')
            return ...
        end
        -- The 0..100 input scale is simulator policy, not native evidence.
        local curve = C_CurveUtil.CreateCurve()
        curve:AddPoint(0, 7)
        curve:AddPoint(25, 80)
        curve:AddPoint(100, 20)
        A_Admin.SetPlayerHealth(5000, 20000)
        assert(one_result(UnitHealthPercent('player', false, curve)) == 80,
            '25 percent must evaluate the supplied scalar curve to 80')
        A_Admin.SetPlayerHealth(12500, 20000)
        assert(one_result(UnitHealthPercent('player', false, curve)) == 50,
            '62.5 percent must interpolate the supplied scalar curve to 50')
        A_Admin.SetPlayerHealth(20000, 20000)
        assert(one_result(UnitHealthPercent('player', false, curve)) == 20)
        "#,
    )
    .expect("supplied scalar curve evaluates current modeled health percentage");
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn unit_health_percent_supplied_color_curve_tracks_live_target_health() {
    let env = env();
    env.exec(
        r#"
        local function one_result(...)
            assert(select('#', ...) == 1, 'health percentage returns one result')
            return ...
        end
        -- The 0..100 input scale is simulator policy, not native evidence.
        local curve = C_CurveUtil.CreateColorCurve()
        curve:AddPoint(0, { r = 1, g = 0, b = 0, a = 1 })
        curve:AddPoint(25, { r = 0, g = 1, b = 0.5, a = 0.5 })
        curve:AddPoint(100, { r = 1, g = 0, b = 1, a = 1 })
        A_Admin.SetTarget('Boss', 63, 1, true)
        A_Admin.SetTargetHealth(5000, 20000)
        local color = one_result(UnitHealthPercent('target', false, curve))
        assert(type(color) == 'table', 'supplied color curve must return a color')
        assert(color.r == 0 and color.g == 1 and color.b == 0.5 and color.a == 0.5)
        A_Admin.SetTargetHealth(12500, 20000)
        color = one_result(UnitHealthPercent('target', false, curve))
        assert(color.r == 0.5 and color.g == 0.5 and color.b == 0.75 and color.a == 0.75)
        A_Admin.SetTargetHealth(20000, 20000)
        color = one_result(UnitHealthPercent('target', false, curve))
        assert(color.r == 1 and color.g == 0 and color.b == 1 and color.a == 1)
        "#,
    )
    .expect("supplied color curve evaluates current modeled target health percentage");
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn unit_health_percent_supplied_nil_preserves_uncurved_queries() {
    let env = env();
    env.exec(
        r#"
        local function one_result(...)
            assert(select('#', ...) == 1, 'health percentage returns one result')
            return ...
        end
        A_Admin.SetPlayerHealth(5000, 20000)
        assert(one_result(UnitHealthPercent('player')) == 25)
        assert(one_result(UnitHealthPercent('player', false, nil)) == 25)
        A_Admin.SetPlayerHealth(12500, 20000)
        assert(one_result(UnitHealthPercent('player')) == 62.5)
        assert(one_result(UnitHealthPercent('player', false, nil)) == 62.5)
        "#,
    )
    .expect("nil and omitted curves preserve ordinary numeric queries");
}

#[cfg(feature = "client-wowforever")]
mod forever_percent {
    use super::env;

    #[test]
    fn health_scalar_tracks_live_normalized_health() {
        env()
            .exec(
                r#"
            local curve = C_CurveUtil.CreateCurve()
            curve:AddPoint(0, 7)
            curve:AddPoint(0.25, 80)
            curve:AddPoint(1, 20)
            for _, sample in ipairs({{5000, 80}, {12500, 50}, {20000, 20}}) do
                A_Admin.SetPlayerHealth(sample[1], 20000)
                assert(select('#', UnitHealthPercent('player', false, curve)) == 1)
                assert(UnitHealthPercent('player', false, curve) == sample[2],
                    'health curve must receive normalized current/max')
            end
        "#,
            )
            .unwrap();
    }

    #[test]
    fn health_color_tracks_live_target_health() {
        let env = env();
        crate::common::load_color_globals(&env);
        env.exec(
            r#"
            local curve = C_CurveUtil.CreateColorCurve()
            curve:AddPoint(0, { r = 1, g = 0, b = 0, a = 1 })
            curve:AddPoint(1, { r = 0, g = 1, b = 1, a = 0 })
            A_Admin.SetTarget('Boss', 63, 1, true)
            for _, fraction in ipairs({0.25, 0.75, 1}) do
                A_Admin.SetTargetHealth(fraction * 20000, 20000)
                assert(select('#', UnitHealthPercent('target', false, curve)) == 1)
                local color = UnitHealthPercent('target', false, curve)
                local r, g, b, a = color:GetRGBA()
                assert(r == 1 - fraction and g == fraction and b == fraction and a == 1 - fraction,
                    'health color must reflect live normalized target health')
            end
        "#,
        )
        .unwrap();
    }

    #[test]
    fn power_scalar_tracks_live_primary_power() {
        env()
            .exec(
                r#"
            local curve = C_CurveUtil.CreateCurve()
            curve:AddPoint(0, 10)
            curve:AddPoint(1, 90)
            for _, sample in ipairs({{2500, 30}, {7500, 70}, {10000, 90}}) do
                A_Admin.SetPlayerPower(sample[1], 10000, 0)
                assert(select('#', UnitPowerPercent('player', 0, false, curve)) == 1)
                assert(UnitPowerPercent('player', 0, false, curve) == sample[2],
                    'power curve must receive normalized current/max')
            end
        "#,
            )
            .unwrap();
    }

    #[test]
    fn power_color_tracks_secondary_combo_points() {
        let env = env();
        crate::common::load_color_globals(&env);
        env.exec(r#"
            local curve = C_CurveUtil.CreateColorCurve()
            curve:SetType(Enum.LuaCurveType.Step)
            for id = 1, 5 do
                curve:AddPoint(id / 5, { r = id / 5, g = 1 - id / 5, b = 0.5, a = 1 })
            end
            A_Admin.SetPlayerPower(2500, 10000, 0)
            for _, points in ipairs({1, 3, 5, 2}) do
                A_Admin.SetPlayerPower(points, 5, 4)
                assert(select('#', UnitPowerPercent('player', 4, true, curve)) == 1)
                local color = UnitPowerPercent('player', 4, true, curve)
                local r, g, b, a = color:GetRGBA()
                assert(r == points / 5 and g == 1 - points / 5 and b == 0.5 and a == 1,
                    'Dino-style color thresholds must follow secondary combo power')
                assert(UnitPowerPercent('player') == 25, 'secondary query must preserve primary power')
            end
        "#).unwrap();
    }

    #[test]
    fn no_curve_and_zero_max_preserve_numeric_policy() {
        env().exec(r#"
            for _, fraction in ipairs({0.25, 0.75}) do
                A_Admin.SetPlayerHealth(fraction * 10000, 10000)
                A_Admin.SetPlayerPower(fraction * 10000, 10000, 0)
                assert(UnitHealthPercent('player') == fraction * 100)
                assert(UnitHealthPercent('player', false, nil) == fraction * 100)
                assert(UnitPowerPercent('player') == fraction * 100)
                assert(UnitPowerPercent('player', 0, true, nil) == fraction * 100)
                assert(select('#', UnitHealthPercent('player')) == 1)
                assert(select('#', UnitHealthPercent('player', false, nil)) == 1)
                assert(select('#', UnitPowerPercent('player')) == 1)
                assert(select('#', UnitPowerPercent('player', 0, true, nil)) == 1)
            end
            local curve = C_CurveUtil.CreateCurve()
            curve:AddPoint(0, 7)
            curve:AddPoint(1, 90)
            A_Admin.SetPlayerHealth(0, 0)
            A_Admin.SetPlayerPower(0, 0, 0)
            assert(UnitHealthPercent('player') == 0)
            assert(UnitPowerPercent('player') == 0)
            assert(UnitHealthPercent('player', false, curve) == 7, 'zero max must evaluate at zero')
            assert(UnitPowerPercent('player', 0, false, curve) == 7, 'zero max must evaluate at zero')
        "#).unwrap();
    }

    #[test]
    fn invalid_curves_are_rejected() {
        env()
            .exec(
                r#"
            for _, curve in ipairs({true, false, 17, {}}) do
                local healthOK, healthError = pcall(UnitHealthPercent, 'player', false, curve)
                assert(not healthOK, 'health must reject unsupported curves')
                assert(string.find(healthError, 'expected LuaCurveObjectBase', 1, true))
                local powerOK, powerError = pcall(UnitPowerPercent, 'player', 0, false, curve)
                assert(not powerOK, 'power must reject unsupported curves')
                assert(string.find(powerError, 'expected LuaCurveObjectBase', 1, true))
            end
        "#,
            )
            .unwrap();
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn rogue_combo_point_bar_uses_supplied_charged_power_points() {
    let ui_dir = crate::common::blizzard_addon_harness::blizzard_ui_dir();
    let env = crate::common::blizzard_addon_harness::new_blizzard_addon_env(&ui_dir);
    env.exec("A_Admin.SetPlayerClass(4); A_Admin.SetPlayerPower(3, 6, 4)")
        .expect("seed Rogue combo points before Blizzard UI loads");
    let overrides = [wow_ui_sim::loader::BlizzardAddonOverride {
        addon: "Blizzard_UnitFrame",
        extra_roots: &["Blizzard_AuraContainer"],
    }];
    let loaded = crate::common::blizzard_addon_harness::load_blizzard_addon_closure_into_env(
        &env,
        &ui_dir,
        &["Blizzard_UnitFrame", "Blizzard_QuickJoin"],
        &overrides,
    );
    assert!(loaded.iter().any(|name| name == "Blizzard_UnitFrame"));
    env.exec(ROGUE_CHARGED_POWER_CONSUMER)
        .expect("original Rogue combo point bar reads charged power indices");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_charged_power_points_follow_supplied_state() {
    env()
        .eval::<()>(
            r#"
            A_Admin.SetUnitChargedPowerPoints("player", {2})
            local charged = GetUnitChargedPowerPoints("player")
            assert(#charged == 1 and charged[1] == 2)
            A_Admin.SetUnitChargedPowerPoints("player", {3, 5})
            charged = GetUnitChargedPowerPoints("player")
            assert(#charged == 2 and charged[1] == 3 and charged[2] == 5)
            assert(not pcall(A_Admin.SetUnitChargedPowerPoints, "player", {[1] = 2, [3] = 5}))
            "#,
        )
        .unwrap();
}

/// See `docs/specs/heal-prediction.md`.
#[cfg(unit_secrecy_api)]
mod heal_prediction {
    use super::env;

    #[test]
    fn supplied_heals_and_absorbs_reach_the_calculator_with_its_limits() {
        env()
            .exec(
                r##"
                A_Admin.SetPartySize(1)
                A_Admin.SetPlayerHealth(700, 1000)
                A_Admin.SetIncomingHeal("player", "player", 100)
                A_Admin.SetIncomingHeal("player", "party1", 300)
                A_Admin.SetUnitAbsorbs("player", 250, 50)
                assert(UnitGetIncomingHeals("player") == 400)
                assert(UnitGetIncomingHeals("player", "party1") == 300)
                assert(UnitGetIncomingHeals("party1") == 0)
                assert(UnitGetIncomingHeals("party4") == nil)
                assert(UnitGetTotalAbsorbs("player") == 250)
                assert(UnitGetTotalHealAbsorbs("player") == 50)

                local calculator = CreateUnitHealPredictionCalculator()
                UnitGetDetailedHealPrediction("player", "player", calculator)
                local function expect(method, ...)
                    local found = { calculator[method](calculator) }
                    for index = 1, select("#", ...) do
                        local wanted = select(index, ...)
                        assert(found[index] == wanted,
                            method .. " " .. index .. ": " .. tostring(found[index]))
                    end
                end
                -- 300 health is missing; the heal absorb takes 50 of 400.
                expect("GetIncomingHeals", 300, 100, 200, true)
                expect("GetHealAbsorbs", 0, false)
                expect("GetDamageAbsorbs", 0, true)
                calculator:SetHealAbsorbMode(Enum.UnitHealAbsorbMode.Total)
                expect("GetHealAbsorbs", 50, false)
                calculator:SetIncomingHealClampMode(Enum.UnitIncomingHealClampMode.MaximumHealth)
                expect("GetIncomingHeals", 400, 100, 300, false)
                calculator:SetDamageAbsorbClampMode(
                    Enum.UnitDamageAbsorbClampMode.MissingHealthWithoutIncomingHeals)
                expect("GetDamageAbsorbs", 250, false)

                A_Admin.SetIncomingHeal("player", "party1", 0)
                assert(UnitGetIncomingHeals("player") == 100)
                "##,
            )
            .expect("supplied heal prediction");
    }

    #[test]
    fn a_heal_of_the_player_counts_while_it_is_cast() {
        env()
            .exec(
                r#"
                A_Admin.SetManualClock(1000)
                ClearTarget()
                local units = {}
                local watcher = CreateFrame("Frame")
                watcher:RegisterEvent("UNIT_HEAL_PREDICTION")
                watcher:SetScript("OnEvent", function(_, _, unit)
                    units[#units + 1] = unit .. ":" .. UnitGetIncomingHeals("player", "player")
                end)
                A_Admin.SetCasting(19750, "Flash of Light", "", 2)
                assert(table.concat(units, " ") == "player:20000", table.concat(units, " "))
                A_Admin.AdvanceTime(3)
                assert(table.concat(units, " ") == "player:20000 player:0", table.concat(units, " "))
                A_Admin.SetCasting(19750, "Flash of Light", "", 2)
                A_Admin.FailCasting()
                assert(UnitGetIncomingHeals("player") == 0)
                assert(#units == 4)
                "#,
            )
            .expect("heal of the player");
    }
}

//! Tests for A_Admin combat API.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

// ============================================================================
// SetInCombat
// ============================================================================

#[test]
fn test_set_in_combat_true() {
    let env = env();
    let in_combat: bool = env
        .eval(
            r#"
            A_Admin.SetInCombat(true)
            return InCombatLockdown()
            "#,
        )
        .unwrap();
    assert!(in_combat);
}

#[test]
fn test_set_in_combat_false() {
    let env = env();
    let in_combat: bool = env
        .eval(
            r#"
            A_Admin.SetInCombat(true)
            A_Admin.SetInCombat(false)
            return InCombatLockdown()
            "#,
        )
        .unwrap();
    assert!(!in_combat);
}

#[test]
fn test_set_in_combat_unit_affecting_combat() {
    let env = env();
    let in_combat: bool = env
        .eval(
            r#"
            A_Admin.SetInCombat(true)
            return UnitAffectingCombat("player")
            "#,
        )
        .unwrap();
    assert!(in_combat);
}

#[test]
fn test_set_in_combat_false_clears_unit_affecting_combat() {
    let env = env();
    let in_combat: bool = env
        .eval(
            r#"
            A_Admin.SetInCombat(true)
            A_Admin.SetInCombat(false)
            return UnitAffectingCombat("player")
            "#,
        )
        .unwrap();
    assert!(!in_combat);
}

// ============================================================================
// SetResting
// ============================================================================

#[test]
fn test_set_resting_true() {
    let env = env();
    let resting: bool = env
        .eval(
            r#"
            A_Admin.SetResting(true)
            return IsResting()
            "#,
        )
        .unwrap();
    assert!(resting);
}

#[test]
fn test_set_resting_false() {
    let env = env();
    let resting: bool = env
        .eval(
            r#"
            A_Admin.SetResting(true)
            A_Admin.SetResting(false)
            return IsResting()
            "#,
        )
        .unwrap();
    assert!(!resting);
}

// ============================================================================
// SetCasting
// ============================================================================

#[test]
fn test_set_casting_shows_spell_name() {
    let env = env();
    let name: String = env
        .eval(
            r#"
            A_Admin.SetCasting(12345, "Fireball", "Interface\\Icons\\spell_fire_fireball", 2.5)
            local n = UnitCastingInfo("player")
            return n
            "#,
        )
        .unwrap();
    assert_eq!(name, "Fireball");
}

#[test]
fn test_set_casting_spell_id_in_ninth_return() {
    let env = env();
    let spell_id: i64 = env
        .eval(
            r#"
            A_Admin.SetCasting(12345, "Fireball", "Interface\\Icons\\spell_fire_fireball", 2.5)
            local n, t, i, s, e, ts, ci, ni, sid = UnitCastingInfo("player")
            return sid
            "#,
        )
        .unwrap();
    assert_eq!(spell_id, 12345);
}

#[test]
fn test_set_casting_icon_path_in_third_return() {
    let env = env();
    let icon: String = env
        .eval(
            r#"
            A_Admin.SetCasting(12345, "Fireball", "Interface\\Icons\\spell_fire_fireball", 2.5)
            local n, t, i = UnitCastingInfo("player")
            return i
            "#,
        )
        .unwrap();
    assert_eq!(icon, "Interface\\Icons\\spell_fire_fireball");
}

#[test]
fn test_set_casting_times_in_milliseconds() {
    let env = env();
    let duration_ms: f64 = env
        .eval(
            r#"
            A_Admin.SetCasting(9001, "Holy Light", "Interface\\Icons\\holy", 1.5)
            local _, _, _, start_ms, end_ms = UnitCastingInfo("player")
            return end_ms - start_ms
            "#,
        )
        .unwrap();
    assert!(
        (duration_ms - 1500.0).abs() < 10.0,
        "cast duration should be ~1500ms, got {duration_ms}"
    );
}

// ============================================================================
// StopCasting
// ============================================================================

#[test]
fn test_stop_casting_clears_info() {
    let env = env();
    let is_nil: bool = env
        .eval(
            r#"
            A_Admin.SetCasting(12345, "Fireball", "Interface\\Icons\\spell_fire_fireball", 2.5)
            A_Admin.StopCasting()
            return UnitCastingInfo("player") == nil
            "#,
        )
        .unwrap();
    assert!(is_nil);
}

#[test]
fn the_admin_cast_sends_its_start_and_the_events_of_a_cancelled_cast() {
    let expected = if cfg!(modern_retail_api) {
        "START INTERRUPTED STOP"
    } else {
        "START FAILED_QUIET STOP"
    };
    let events: String = env()
        .eval(
            r#"
            local prefix, seen = "UNIT_SPELLCAST_", {}
            local frame = CreateFrame("Frame")
            for _, name in ipairs({"START", "STOP", "SUCCEEDED", "FAILED", "FAILED_QUIET", "INTERRUPTED"}) do
                frame:RegisterEvent(prefix .. name)
            end
            local first
            frame:SetScript("OnEvent", function(_, event, unit, cast)
                first = first or cast
                assert(unit == "player" and cast ~= nil and cast == first, event)
                assert((UnitCastingInfo("player") ~= nil) == (event == prefix .. "START"), event)
                table.insert(seen, (event:gsub(prefix, "")))
            end)
            A_Admin.SetCasting(19750, "Fixture", "", 30)
            A_Admin.StopCasting()
            A_Admin.StopCasting()
            return table.concat(seen, " ")
            "#,
        )
        .unwrap();
    assert_eq!(events, expected);
}

#[test]
fn test_stop_casting_without_cast_is_noop() {
    let env = env();
    let is_nil: bool = env
        .eval(
            r#"
            A_Admin.StopCasting()
            return UnitCastingInfo("player") == nil
            "#,
        )
        .unwrap();
    assert!(is_nil);
}

// ============================================================================
// SetGCD
// ============================================================================

#[test]
fn test_set_gcd_shows_on_spell_cooldown() {
    let env = env();
    let duration: f64 = env
        .eval(
            r#"
            A_Admin.SetGCD(1.5)
            local info = C_Spell.GetSpellCooldown(853)
            return info.duration
            "#,
        )
        .unwrap();
    assert!(
        (duration - 1.5).abs() < 0.01,
        "GCD duration should be ~1.5, got {duration}"
    );
}

#[test]
fn test_set_gcd_is_enabled() {
    let env = env();
    let enabled: bool = env
        .eval(
            r#"
            A_Admin.SetGCD(1.5)
            local info = C_Spell.GetSpellCooldown(853)
            return info.isEnabled
            "#,
        )
        .unwrap();
    assert!(enabled);
}

// ============================================================================
// SetSpellCooldown
// ============================================================================

#[test]
fn test_set_spell_cooldown_duration() {
    let env = env();
    let duration: f64 = env
        .eval(
            r#"
            A_Admin.SetSpellCooldown(12345, 8.0)
            local info = C_Spell.GetSpellCooldown(12345)
            return info.duration
            "#,
        )
        .unwrap();
    assert!(
        (duration - 8.0).abs() < 0.01,
        "spell cooldown duration should be ~8.0, got {duration}"
    );
}

#[test]
fn test_set_spell_cooldown_different_spells_independent() {
    let env = env();
    let (dur_a, dur_b): (f64, f64) = env
        .eval(
            r#"
            A_Admin.SetSpellCooldown(11111, 3.0)
            A_Admin.SetSpellCooldown(22222, 15.0)
            local a = C_Spell.GetSpellCooldown(11111)
            local b = C_Spell.GetSpellCooldown(22222)
            return a.duration, b.duration
            "#,
        )
        .unwrap();
    assert!(
        (dur_a - 3.0).abs() < 0.01,
        "spell 11111 duration ~3.0, got {dur_a}"
    );
    assert!(
        (dur_b - 15.0).abs() < 0.01,
        "spell 22222 duration ~15.0, got {dur_b}"
    );
}

#[test]
fn test_set_spell_cooldown_mod_rate_is_one() {
    let env = env();
    let mod_rate: f64 = env
        .eval(
            r#"
            A_Admin.SetSpellCooldown(12345, 8.0)
            local info = C_Spell.GetSpellCooldown(12345)
            return info.modRate
            "#,
        )
        .unwrap();
    assert!((mod_rate - 1.0).abs() < 0.001);
}

// ============================================================================
// SetSpellInRange
// ============================================================================

/// Hammer of Justice (853) is in slot 1. Wrath has the global query only, with 1 and 0.
const RANGE_HELPERS: &str = r#"
    A_Admin.SetActionSlot(1, 853)
    function expectRange(unit, expected)
        local actual
        if C_ActionBar and C_ActionBar.IsActionInRange then
            actual = C_ActionBar.IsActionInRange(1, unit)
        else
            actual = IsActionInRange(1, unit)
            if actual ~= nil then actual = actual == 1 end
        end
        assert(actual == expected, tostring(unit) .. ": " .. tostring(actual))
    end
"#;

fn range_env() -> WowLuaEnv {
    let env = env();
    env.exec(RANGE_HELPERS).unwrap();
    env
}

/// Flash of Light (19750) is helpful, so the player and a member of the party are both possible units.
#[test]
fn a_supplied_range_belongs_to_one_unit_until_it_is_cleared() {
    range_env()
        .exec(
            r#"
            A_Admin.SetPartySize(1)
            A_Admin.SetActionSlot(1, 19750)
            expectRange("player", nil)
            TargetUnit("party1")
            A_Admin.SetSpellInRange(19750, "target", false)
            expectRange(nil, false)
            expectRange("player", nil)
            A_Admin.SetSpellInRange(19750, "player", true)
            expectRange(nil, false)
            TargetUnit("player")
            expectRange(nil, true)
            A_Admin.SetSpellInRange(19750, "player", nil)
            expectRange(nil, nil)
            expectRange("party1", false)
            "#,
        )
        .unwrap();
}

#[test]
fn a_supplied_range_needs_a_real_spell_a_present_unit_and_a_boolean() {
    range_env()
        .exec(
            r#"
            TargetUnit("enemy1")
            A_Admin.SetSpellInRange(853, "target", true)
            local function refused(...)
                local ok, message = pcall(A_Admin.SetSpellInRange, ...)
                assert(not ok, "accepted")
                assert(message:find("A_Admin.SetSpellInRange", 1, true), message)
            end
            refused(0, "target", false)
            refused(853.5, "target", false)
            refused("853", "target", false)
            refused(999999999, "target", false)
            refused(853, "missing", false)
            refused(853, nil, false)
            refused(853, "target", 0)
            expectRange("target", true)
            "#,
        )
        .unwrap();
}

/// `C_Spell.IsSpellInRange` gives booleans; Wrath does not have it. The global function gives 1 and 0;
/// Retail, PTR and Forever do not have it. Mists, Era and Anniversary have both. The spell needs a
/// unit that it can have (clean room answer 328, A2).
#[test]
fn a_supplied_range_is_the_result_of_the_spell_query_of_the_client() {
    range_env()
        .exec(
            r#"
            A_Admin.LearnSpell(853)
            local namespaced = C_Spell and C_Spell.IsSpellInRange
            assert(namespaced or IsSpellInRange, "a spell query")
            local legacy = { [true] = 1, [false] = 0 }
            local function expect(unit, value)
                assert(not namespaced or namespaced(853, unit) == value, unit)
                local global = IsSpellInRange
                assert(not global or global(853, unit) == legacy[value], unit .. " global")
            end
            -- A harmful spell cannot have the player: no check, also with a supplied value.
            expect("player", nil)
            A_Admin.SetSpellInRange(853, "player", false)
            expect("player", nil)
            A_Admin.SetSpellInRange(853, "player", nil)
            TargetUnit("enemy1")
            expect("target", true)
            A_Admin.SetSpellInRange(853, "target", false)
            expect("target", false)
            A_Admin.SetSpellInRange(853, "target", nil)
            expect("target", true)
            "#,
        )
        .unwrap();
}

#[cfg(modern_retail_api)]
#[test]
fn a_supplied_range_gives_the_action_a_range_requirement() {
    range_env()
        .exec(
            r#"
            assert(not C_ActionBar.HasRangeRequirements(1))
            A_Admin.SetSpellInRange(853, "player", false)
            assert(C_ActionBar.HasRangeRequirements(1))
            A_Admin.SetSpellInRange(853, "player", nil)
            assert(not C_ActionBar.HasRangeRequirements(1))
            "#,
        )
        .unwrap();
}

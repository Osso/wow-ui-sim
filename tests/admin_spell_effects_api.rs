//! Tests for spell damage/healing application.

use crate::common::player_cast::{DAMAGE_SPELL, HEAL_SPELL, cast_to_the_end};
use wow_ui_sim::lua_api::WowLuaEnv;

const DAMAGE: u32 = DAMAGE_SPELL.0;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.exec("A_Admin.SetManualClock(1000)").expect("set clock");
    env
}

fn health(env: &WowLuaEnv, unit: &str) -> i32 {
    env.eval(&format!("return UnitHealth('{unit}')")).unwrap()
}

/// The units of the `UNIT_HEALTH` events that `spell_id` sends after `setup`.
fn health_events(setup: &str, spell_id: u32) -> String {
    let env = env();
    env.exec(setup).unwrap();
    env.exec(
        r#"
        healthUnits = {}
        local f = CreateFrame("Frame")
        f:RegisterEvent("UNIT_HEALTH")
        f:SetScript("OnEvent", function(_, _, unit) table.insert(healthUnits, unit) end)
        "#,
    )
    .unwrap();
    cast_to_the_end(&env, spell_id, None);
    env.eval("return table.concat(healthUnits, ',')").unwrap()
}

// ============================================================================
// Damage spells
// ============================================================================

#[test]
fn test_damage_spell_reduces_enemy_health() {
    let env = env();
    env.exec(r#"A_Admin.SetTarget("Boss", 63, 1, true)"#)
        .unwrap();
    let before = health(&env, "target");
    cast_to_the_end(&env, DAMAGE, None);
    assert_eq!(before - health(&env, "target"), DAMAGE_SPELL.1);
}

#[test]
fn test_damage_spell_blocked_on_friendly() {
    let env = env();
    env.exec(r#"A_Admin.SetTarget("Ally", 63, 1, false)"#)
        .unwrap();
    let before = health(&env, "target");
    cast_to_the_end(&env, DAMAGE, None);
    assert_eq!(
        before,
        health(&env, "target"),
        "friendly target health should not change"
    );
}

#[test]
fn test_damage_spell_blocked_no_target() {
    let env = env();
    // Should not error when no target is set
    cast_to_the_end(&env, DAMAGE, None);
    assert!(health(&env, "player") > 0);
}

#[test]
fn test_damage_clamps_to_zero() {
    let env = env();
    env.exec(r#"A_Admin.SetTarget("Boss", 63, 1, true) A_Admin.SetTargetHealth(100, 100000)"#)
        .unwrap();
    cast_to_the_end(&env, DAMAGE, None);
    assert_eq!(health(&env, "target"), 0, "health should clamp to 0");
}

#[test]
fn test_damage_fires_unit_health_event() {
    let units = health_events(r#"A_Admin.SetTarget("Boss", 63, 1, true)"#, DAMAGE);
    assert!(!units.is_empty(), "UNIT_HEALTH should fire on damage");
}

// ============================================================================
// Healing spells
// ============================================================================

#[test]
fn test_heal_spell_increases_friendly_health() {
    let env = env();
    env.exec(r#"A_Admin.SetTarget("Ally", 63, 1, false) A_Admin.SetTargetHealth(50000, 200000)"#)
        .unwrap();
    cast_to_the_end(&env, HEAL_SPELL, None);
    assert_eq!(health(&env, "target"), 70_000);
}

#[test]
fn test_heal_spell_no_target_heals_self() {
    let env = env();
    env.exec("A_Admin.SetPlayerHealth(50000, 200000)").unwrap();
    cast_to_the_end(&env, HEAL_SPELL, None);
    assert_eq!(health(&env, "player"), 70_000);
}

#[test]
fn test_heal_spell_enemy_target_heals_self() {
    let env = env();
    env.exec(r#"A_Admin.SetPlayerHealth(50000, 200000) A_Admin.SetTarget("Boss", 63, 1, true)"#)
        .unwrap();
    cast_to_the_end(&env, HEAL_SPELL, None);
    assert_eq!(health(&env, "player"), 70_000);
}

#[test]
fn test_heal_clamps_to_max() {
    let env = env();
    env.exec("A_Admin.SetPlayerHealth(195000, 200000)").unwrap();
    cast_to_the_end(&env, HEAL_SPELL, None);
    assert_eq!(
        health(&env, "player"),
        200_000,
        "health should clamp to max"
    );
}

#[test]
fn test_heal_fires_unit_health_event() {
    let units = health_events("A_Admin.SetPlayerHealth(50000, 200000)", HEAL_SPELL);
    assert!(!units.is_empty(), "UNIT_HEALTH should fire on heal");
}

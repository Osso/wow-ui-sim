//! The unit of a cast: `autoSelfCast` and dead units. See `docs/specs/spell-class.md`, "The unit of a
//! cast".
use wow_ui_sim::lua_api::WowLuaEnv;

/// Position of the unit name in `UNIT_SPELLCAST_SENT`.
const SENT_TARGET: u32 = if cfg!(feature = "client-wrath") { 4 } else { 2 };

const RESURRECTION: u32 = 2006;
const SOULSTONE: u32 = 20707;
const REFUSED: &str = "refused";
/// The spell waits for a click on a unit. Wrath has no targeting cursor here (UNKNOWN).
const CURSOR: &str = "cursor";
const NO_FIT: &str = if cfg!(feature = "client-wrath") {
    REFUSED
} else {
    CURSOR
};

/// Cast `spell` after `setup`, with the Lua text `unit` as the second argument. The result is
/// `REFUSED`, `CURSOR` or the token of the unit that gets the spell.
fn unit_of_cast(setup: &str, spell: u32, unit: &str) -> String {
    let env = WowLuaEnv::new().expect("create env");
    env.exec(&format!(
        r#"
        A_Admin.SetManualClock(1000)
        A_Admin.SetPlayerPower(100000, 100000, 0)
        A_Admin.SetPartySize(1)
        A_Admin.LearnSpell({spell})
        {setup}
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("UNIT_SPELLCAST_SENT")
        watcher:RegisterEvent("UNIT_SPELLCAST_FAILED")
        watcher:SetScript("OnEvent", function(_, event, ...)
            local name = select({SENT_TARGET}, ...)
            RESULT = RESULT or (event == "UNIT_SPELLCAST_FAILED" and "{REFUSED}")
                or (name == UnitName("player") and "player")
                or (name == UnitName("party1") and "party1") or "no unit"
        end)
        CastSpellByID({spell}, {unit})
        if SpellIsTargeting() then RESULT = (RESULT or "") .. "{CURSOR}" end
        "#
    ))
    .expect("cast a spell");
    env.eval("return RESULT or 'no event'").unwrap()
}

/// `autoSelfCast` and the target of a cast without a named unit. The order after the first unit is
/// VERIFIED on Retail, Mists, PTR and Forever (clean room answer 328, B), INFERRED on Era and
/// Anniversary, UNKNOWN on Wrath. INFERRED: the first unit of `CastSpellByID`, which these tests call.
/// Without a unit that fits, the targeting cursor starts (answer 331, B1).
#[cfg(not(feature = "client-wrath"))]
mod without_a_named_unit {
    use super::*;

    fn unit_with_setting(setting: u32, target: &str, spell: u32) -> String {
        let setup = format!("C_CVar.SetCVar('autoSelfCast', '{setting}') {target}");
        unit_of_cast(&setup, spell, "nil")
    }

    #[test]
    fn the_setting_gives_a_heal_without_a_friend_to_the_player() {
        for target in ["ClearTarget()", "TargetUnit('enemy1')"] {
            assert_eq!(unit_with_setting(1, target, 19750), "player", "{target}");
            assert_eq!(unit_with_setting(0, target, 19750), CURSOR, "{target}");
        }
    }

    #[test]
    fn a_friendly_target_keeps_the_heal() {
        let dead = "A_Admin.KillPartyMember(1) TargetUnit('party1')";
        for setting in [0, 1] {
            let living = unit_with_setting(setting, "TargetUnit('party1')", 19750);
            assert_eq!(living, "party1");
            // The setting does not send a refused friend's heal to the player.
            assert_eq!(unit_with_setting(setting, dead, 19750), CURSOR);
        }
    }

    #[test]
    fn a_soft_friend_gets_the_heal_before_the_player() {
        let soft = "C_CVar.SetCVar('SoftTargetFriend', '3') A_Admin.SetSoftTargets(nil, 'party1')";
        for target in ["ClearTarget()", "TargetUnit('enemy1')"] {
            let setup = format!("{target} {soft}");
            assert_eq!(unit_with_setting(1, &setup, 19750), "party1", "{target}");
        }
    }

    /// Divine Shield 642 and Consecration 26573 have no unit in their mask.
    #[test]
    fn the_setting_does_not_stop_a_spell_without_a_unit() {
        for spell in [642, 26573] {
            let result = unit_with_setting(0, "ClearTarget()", spell);
            assert_eq!(result, "no unit", "{spell}");
        }
    }

    #[test]
    fn a_resurrection_takes_a_dead_friendly_target_only() {
        let dead = "A_Admin.KillPartyMember(1) TargetUnit('party1')";
        assert_eq!(unit_with_setting(1, dead, RESURRECTION), "party1");
        for target in ["ClearTarget()", "TargetUnit('party1')"] {
            let result = unit_with_setting(1, target, RESURRECTION);
            assert_eq!(result, CURSOR, "{target}");
        }
    }
}

/// Clean room answer 331, A3: the target GUID of a spell with an empty mask is empty, with or without
/// the key and a target. INFERRED: the nil name, and the same for a named unit.
#[test]
fn a_spell_on_the_caster_only_names_no_unit() {
    let friend = "TargetUnit('party1')";
    let key = "SetModifiedClick('SELFCAST', 'ALT') A_Admin.SetAltKeyDown(true)";
    // Divine Shield, Cat Form, Consecration.
    for spell in [642, 768, 26573] {
        for setup in ["", friend, key, &format!("{key} {friend}")] {
            for unit in ["nil", "'party1'"] {
                let result = unit_of_cast(setup, spell, unit);
                assert_eq!(result, "no unit", "{spell} {setup} {unit}");
            }
        }
    }
}

/// VERIFIED on Retail, PTR, Forever and Mists: the cast has the rule of the range check for a dead unit
/// (clean room answer 331, C1), and for a living friend the targeting cursor starts (C2).
#[test]
fn a_resurrection_is_cast_on_a_dead_friend_only() {
    let result = |setup| unit_of_cast(setup, RESURRECTION, "'party1'");
    assert_eq!(result("A_Admin.KillPartyMember(1)"), "party1");
    assert_eq!(result(""), NO_FIT);
}

/// The same rule: Soulstone has the attribute for a dead friend on Retail, PTR and Mists only.
#[test]
fn the_attribute_lets_a_helpful_spell_have_a_dead_friend() {
    let has_attribute = cfg!(any(feature = "retail-12-1-5", feature = "client-mists"));
    let dead = unit_of_cast("A_Admin.KillPartyMember(1)", SOULSTONE, "'party1'");
    assert_eq!(dead, if has_attribute { "party1" } else { NO_FIT });
    assert_eq!(unit_of_cast("", SOULSTONE, "'party1'"), "party1");
}

/// Wrath has no targeting cursor here (UNKNOWN), so a cast keeps the result that it had without one.
#[cfg(feature = "client-wrath")]
mod without_a_cursor {
    use super::*;

    #[test]
    fn a_heal_on_the_target_token_without_a_fitting_target_is_refused() {
        for target in ["ClearTarget()", "TargetUnit('enemy1')"] {
            assert_eq!(unit_of_cast(target, 19750, "'target'"), REFUSED, "{target}");
        }
        let friend = unit_of_cast("TargetUnit('party1')", 19750, "'target'");
        assert_eq!(friend, "party1");
    }

    #[test]
    fn a_heal_without_a_unit_names_the_dead_friendly_target() {
        let dead = "A_Admin.KillPartyMember(1) TargetUnit('party1')";
        assert_eq!(unit_of_cast(dead, 19750, "nil"), "party1");
    }
}

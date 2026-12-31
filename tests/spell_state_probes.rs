//! Integration tests for `src/lua_api/globals/spell_state_probes.rs`.

use wow_ui_sim::lua_api::WowLuaEnv;
#[cfg(not(modern_retail_api))]
use wow_ui_sim::lua_api::state::PetSpell;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

// ── IsCurrentSpell / IsCurrentAction ──────────────────────────────────────────

#[test]
fn is_current_spell_matches_active_cast() {
    let env = env();
    env.exec("CastSpellByID(19750)").unwrap();
    let b: bool = env.eval("return C_Spell.IsCurrentSpell(19750)").unwrap();
    assert!(b);
}

#[test]
fn is_current_spell_false_for_different_id() {
    let env = env();
    env.exec("CastSpellByID(19750)").unwrap();
    let b: bool = env.eval("return C_Spell.IsCurrentSpell(7)").unwrap();
    assert!(!b);
}

#[test]
fn is_current_action_matches_action_bar_to_cast() {
    let env = env();
    env.state().borrow_mut().action_bars.insert(99, 19750);
    env.exec("CastSpellByID(19750)").unwrap();
    let b: bool = env.eval("return IsCurrentAction(99)").unwrap();
    assert!(b);
}

#[test]
fn c_action_bar_is_current_action_follows_cast_lifecycle() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        state.action_bars.insert(99, 19750);
        state.action_bars.insert(98, 7);
        state.action_bars.remove(&97);
    }
    env.exec(
        r#"
        local function assert_result(expected, ...)
            assert(select('#', ...) == 1, 'IsCurrentAction returns one value')
            local value = ...
            assert(type(value) == 'boolean', 'IsCurrentAction returns a boolean')
            assert(value == expected, 'unexpected current-action result')
        end
        assert_result(false, C_ActionBar.IsCurrentAction(99))
        assert_result(false, C_ActionBar.IsCurrentAction(98))
        assert_result(false, C_ActionBar.IsCurrentAction(97))

        CastSpellByID(19750)
        assert(C_Spell.IsCurrentSpell(19750), 'CastSpellByID must create the active cast')
        assert_result(true, C_ActionBar.IsCurrentAction(99))
        assert_result(false, C_ActionBar.IsCurrentAction(98))
        assert_result(false, C_ActionBar.IsCurrentAction(97))

        assert(SpellStopCasting(), 'SpellStopCasting must stop the active cast')
        assert(not C_Spell.IsCurrentSpell(19750))
        assert_result(false, C_ActionBar.IsCurrentAction(99))
        assert_result(false, C_ActionBar.IsCurrentAction(98))
        assert_result(false, C_ActionBar.IsCurrentAction(97))
        "#,
    )
    .expect("namespace current-action queries follow the actual cast lifecycle");
}

#[test]
fn c_action_bar_is_current_action_reflects_slot_changes_during_cast() {
    let env = env();
    env.state().borrow_mut().action_bars.insert(99, 19750);
    env.exec(
        "CastSpellByID(19750); assert(C_Spell.IsCurrentSpell(19750)); assert(C_ActionBar.IsCurrentAction(99))",
    )
    .expect("the assigned spell is current after the actual cast producer runs");

    env.state().borrow_mut().action_bars.insert(99, 7);
    env.exec(
        "assert(C_Spell.IsCurrentSpell(19750)); assert(C_ActionBar.IsCurrentAction(99) == false)",
    )
    .expect("remapping the slot changes the predicate without changing the cast");

    env.state().borrow_mut().action_bars.insert(99, 19750);
    env.exec(
        "assert(C_Spell.IsCurrentSpell(19750)); assert(C_ActionBar.IsCurrentAction(99) == true)",
    )
    .expect("restoring the slot observes the same active cast");

    env.state().borrow_mut().action_bars.remove(&99);
    env.exec(
        "assert(C_Spell.IsCurrentSpell(19750)); assert(C_ActionBar.IsCurrentAction(99) == false)",
    )
    .expect("removing the slot clears the predicate while the cast stays active");
}

// ── IsSpellKnown ──────────────────────────────────────────────────────────────

#[test]
fn is_spell_known_reads_state_set() {
    let env = env();
    env.state().borrow_mut().known_spells.insert(12345);
    let b: bool = env.eval("return C_SpellBook.IsSpellKnown(12345)").unwrap();
    assert!(b);
}

#[test]
fn is_spell_known_false_for_unknown_id() {
    let env = env();
    let b: bool = env.eval("return C_SpellBook.IsSpellKnown(99999)").unwrap();
    assert!(!b);
}

/// Swift Palomino, a collected mount of the default character. No book lists it.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-wowforever"
))]
#[test]
fn the_spell_of_a_mount_is_known_while_the_mount_is_collected() {
    env()
        .exec(
            r#"
            local MOUNT, SPELL = C_MountJournal.GetMountFromSpell(23227), 23227
            assert(C_SpellBook.IsSpellKnown(SPELL))
            assert(C_SpellBook.IsSpellInSpellBook(SPELL) == false)
            assert(C_SpellBook.FindSpellBookSlotForSpell(SPELL) == nil)
            A_Admin.SetMountCollected(MOUNT, false)
            assert(not C_SpellBook.IsSpellKnown(SPELL))
            A_Admin.SetMountCollected(MOUNT, true)
            assert(C_SpellBook.IsSpellKnown(SPELL))
            "#,
        )
        .expect("known mount spell");
}

/// Blacksmithing and Mining are the two professions of the default character.
#[test]
fn the_spells_of_a_profession_are_known_until_it_is_abandoned() {
    env()
        .exec(
            r#"
            local function known(expected, ...)
                for _, spell in ipairs({ ... }) do
                    assert(C_SpellBook.IsSpellKnown(spell) == expected, spell)
                end
            end
            known(true, 2018, 2575, 2576, 2657)
            A_Admin.UnlearnProfession(186)
            known(true, 2018)
            known(false, 2575, 2576, 2657)
            "#,
        )
        .expect("known profession spells");
}

/// The other clients have this global from the stock Blizzard_DeprecatedSpellBook.
#[cfg(feature = "client-wrath")]
#[test]
fn is_spell_known_or_overrides_alias() {
    let env = env();
    env.state().borrow_mut().known_spells.insert(1);
    let b: bool = env.eval("return IsSpellKnownOrOverridesKnown(1)").unwrap();
    assert!(b);
}

// ── IsSpellInRange / IsItemInRange ────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn is_spell_in_range_requires_known_spell_and_visible_unit() {
    let env = env();
    env.state().borrow_mut().known_spells.insert(19750);
    // No target → nil; known spell and reachable player → 1.
    let missing: bool = env
        .eval(r#"return IsSpellInRange(19750, "target") == nil"#)
        .unwrap();
    assert!(missing);
    let result: i32 = env
        .eval(r#"return IsSpellInRange(19750, "player")"#)
        .unwrap();
    assert_eq!(result, 1);
}

/// Clean room answer 540, 5: without a unit it is the target, or the player with the self-cast key.
#[test]
#[cfg(not(modern_retail_api))]
fn is_spell_in_range_without_a_unit_uses_the_unit_of_a_cast() {
    let env = env();
    env.exec(
        r#"
        SetModifiedClick("SELFCAST", "ALT")
        assert(IsSpellInRange(19750) == nil, "no target")
        A_Admin.SetAltKeyDown(true)
        assert(IsSpellInRange(19750) == 1, "the player")
        A_Admin.SetAltKeyDown(false)
        TargetUnit("player")
        assert(IsSpellInRange(19750) == 1, "the target")
        "#,
    )
    .unwrap();
}

#[test]
fn is_item_in_range_follows_unit_reachability() {
    let env = env();
    let function = if wow_ui_sim::client_profile::ACTIVE.has_legacy_item_globals() {
        "IsItemInRange"
    } else {
        "C_Item.IsItemInRange"
    };
    let b: bool = env
        .eval(&format!(r#"return {function}(6948, "player")"#))
        .unwrap();
    assert!(b);
    let b: bool = env
        .eval(&format!(r#"return {function}(6948, "")"#))
        .unwrap();
    assert!(!b);
}

// ── IsHarmfulSpell / IsHelpfulSpell ───────────────────────────────────────────

/// The supplied class wins over the class of the spell data: Flash Heal is a heal.
/// `tests/spell_class.rs` has the other clients.
#[cfg(feature = "client-wrath")]
#[test]
fn is_harmful_spell_reads_state_set() {
    env()
        .exec(
            r#"
        A_Admin.SetSpellTargeting(2061, "harmful")
        assert(IsHarmfulSpell(2061) == 1 and IsHelpfulSpell(2061) == nil)
        "#,
        )
        .unwrap();
}

/// Fireball is an attack.
#[cfg(feature = "client-wrath")]
#[test]
fn is_helpful_spell_reads_state_set() {
    env()
        .exec(
            r#"
        A_Admin.SetSpellTargeting(133, "helpful")
        assert(IsHelpfulSpell(133) == 1 and IsHarmfulSpell(133) == nil)
        "#,
        )
        .unwrap();
}

// ── IsUsableSpell ─────────────────────────────────────────────────────────────

#[test]
fn is_usable_spell_true_when_known_and_no_cooldown() {
    let env = env();
    env.state().borrow_mut().known_spells.insert(642);
    let (usable, no_mana): (bool, bool) = env.eval("return C_Spell.IsSpellUsable(642)").unwrap();
    assert!(usable);
    assert!(!no_mana);
}

#[test]
fn spell_readiness_false_on_cooldown() {
    let env = env();
    {
        use wow_ui_sim::lua_api::state::SpellCooldownState;
        let mut st = env.state().borrow_mut();
        st.known_spells.insert(642); // has spell data
        let start = st.start_time.elapsed().as_secs_f64();
        st.spell_cooldowns.insert(
            642,
            SpellCooldownState {
                start,
                duration: 3.0,
            },
        );
    }
    // Usability and cooldown readiness are separate successor observables.
    let (usable, active): (bool, bool) = env
        .eval("return C_Spell.IsSpellUsable(642), C_Spell.GetSpellCooldown(642).isActive")
        .unwrap();
    assert!(usable);
    assert!(active);
}

/// A cooldown does not change the result (`docs/specs/spell-usability.md`).
#[cfg(not(modern_retail_api))]
#[test]
fn global_is_usable_spell_ignores_a_running_cooldown() {
    let env = env();
    env.state().borrow_mut().known_spells.insert(853);
    env.exec(
        r#"
        A_Admin.SetManualClock(1000)
        A_Admin.SetTarget("Boss", 63, 1, true)
        assert(IsUsableSpell(853), "ready before the cast")
        CastSpellByID(853) -- Hammer of Justice, 60 s on these clients
        local _, duration = GetSpellCooldown(853)
        assert(duration > 0, "the cooldown runs")
        assert(IsUsableSpell(853), "usable on cooldown")
        "#,
    )
    .unwrap();
}

// ── HasPetSpells ──────────────────────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn has_pet_spells_nil_when_empty() {
    let env = env();
    let is_nil: bool = env.eval("return HasPetSpells() == nil").unwrap();
    assert!(is_nil);
}

#[test]
#[cfg(not(modern_retail_api))]
fn has_pet_spells_returns_count_when_populated() {
    let env = env();
    {
        let mut st = env.state().borrow_mut();
        st.player.class_index = 3;
        st.pet.spells = (1..=3)
            .map(|spell_id| PetSpell {
                spell_id,
                ..PetSpell::default()
            })
            .collect();
    }
    let (count, token): (i64, String) = env.eval("return HasPetSpells()").unwrap();
    assert_eq!((count, token.as_str()), (3, "PET"));
}

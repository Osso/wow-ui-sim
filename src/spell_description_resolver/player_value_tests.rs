//! Values of the player in `${...}`. INFERRED: `$rap` and `$sta` are `$RAP` and `$STA`.

use super::*;

/// The attack power is 200 + 10 for each level.
fn player(level: i32) -> SimState {
    let mut sim = SimState::default();
    sim.cvars.set_temporary("breakUpLargeNumbers", "0");
    sim.player.level = level;
    sim.player.stats.strength = 100.0;
    sim.player.stats.agility = 100.0;
    sim.player.stats.stamina = 200.0;
    sim
}

#[test]
fn a_name_in_lower_case_is_the_same_value() {
    let sim = player(10);
    for (text, shown) in [
        ("${$rap}", "300"),
        ("${$RAP}", "300"),
        ("${$sta*2}", "400"),
        ("${$STA*2}", "400"),
    ] {
        assert_eq!(resolve_text(&sim, 0, text), shown, "{text}");
    }
    let has_value = |token| parse_special_value_token(&Reader::new(&sim), token).is_some();
    assert!(!has_value("rapid") && !has_value("stacks"));
}

#[cfg(feature = "client-wrath")]
#[test]
fn wrath_spells_read_the_ranged_attack_power_and_the_stamina() {
    let sim = player(10);
    assert_eq!(
        resolve_spell_description(&sim, 3044),
        "An instant shot that causes 60 Arcane damage."
    );
    // 50, 3 for each level from 8, and 5% of the stamina.
    let totem = resolve_spell_description(&sim, 5730);
    assert!(totem.contains("Stoneclaw Totem with 66"), "{totem}");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_spells_read_the_spirit() {
    let mut sim = player(30);
    // Life Tap: 20 + 10 levels. Dark Sacrifice: 5 ticks of 80 + 8 levels.
    for (spirit, health, mana) in [(0.0, 30, 440), (30.0, 60, 470)] {
        sim.player.stats.spirit = spirit;
        assert_eq!(
            resolve_spell_description(&sim, 1454),
            format!(
                "Converts {health} Health into {health} Mana for you. Spirit increases the amount converted."
            )
        );
        assert_eq!(
            resolve_spell_description(&sim, 1_277_324),
            format!("Cannibalize 440 of your own Health over 15 sec to gain {mana} Mana.")
        );
    }
}

#[cfg(feature = "client-mists")]
#[test]
fn mists_spells_read_the_health_the_strength_and_gte() {
    let mut sim = player(90);
    sim.player.health_max = 1000;
    assert_eq!(resolve_spell_description(&sim, 1454), "Restores 150 mana.");
    // ((1100 - 2 * 100) * 1.8) / 3.
    let barrier = resolve_spell_description(&sim, 112_048);
    assert!(
        barrier.starts_with("Raise your shield, absorbing 540 damage for the next 6 sec."),
        "{barrier}"
    );
    // The factor of the attack power is 0.35, with 0.4 from level 80 and 0.75 from level 85: 1650. The amount is
    // 13671 to 14371.
    let slam = resolve_spell_description(&sim, 23_922);
    assert!(
        slam.starts_with("Slam the target with your shield, causing 15321 to 16021 damage."),
        "{slam}"
    );
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn shield_of_the_righteous_reads_the_attribute_of_the_specialization() {
    let mut sim = player(80);
    sim.player.class_index = 2;
    sim.player.stats.strength = 500.0;
    sim.player.stats.intellect = 300.0;
    for (specialization, armor) in [(1, 480), (2, 800)] {
        sim.player.active_spec_index = specialization;
        let text = resolve_spell_description(&sim, 53600);
        let part = format!("increasing your Armor by {armor} for 4.5 sec.");
        assert!(text.contains(&part), "{text}");
    }
}

/// The shared Retail text has `$<shield>`, which the resolver does not know.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn ice_barrier_reads_the_maximum_health() {
    let mut sim = player(80);
    sim.player.health_max = 1000;
    let bonus = 1.0 + sim.player.stats.versatility_pct() / 100.0;
    let text = resolve_spell_description(&sim, 11426);
    let part = format!("absorbing {:.0} damage", 350.0 * bonus);
    assert!(text.contains(&part), "{text}");
}

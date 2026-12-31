use super::*;
use crate::item_effect_texts::spell_description;
use crate::lua_api::state::SimState;
#[cfg(feature = "client-mists")]
use crate::spell_description_resolver::{resolve_spell_description, resolve_tooltip_description};

/// The row that the text of the spell names.
fn row_of_text(spell_id: u32) -> AmountKey {
    let text = spell_description(spell_id).expect("text");
    let (_, marker) = text.split_once('#').expect("marker");
    let digits = marker.split(|letter: char| !letter.is_ascii_digit()).next();
    let number = digits.and_then(|digits| digits.parse().ok()).expect("row");
    AmountKey::Number(number)
}

/// The limits of the first amount in the generated text of the spell.
fn limits(spell_id: u32, levels: Levels) -> (f32, f32) {
    let player = SimState::default().player;
    limits_of(row_of_text(spell_id), 's', levels, &player)
}

fn limits_of(key: AmountKey, letter: char, levels: Levels, player: &PlayerState) -> (f32, f32) {
    let power = Power {
        player,
        has_modifiers: false,
        pet: None,
    };
    amount(key, letter, levels, power, None).expect("amount")
}

fn player(level: u32) -> Levels {
    Levels {
        player: level,
        item: None,
    }
}

#[cfg(not(feature = "client-wowforever"))]
fn item(level: u32, kind: ItemKind) -> Levels {
    Levels {
        player: 90,
        item: Some((level, kind)),
    }
}

#[track_caller]
fn assert_near(actual: f32, expected: f32) {
    let tolerance = expected.abs() * 1e-5;
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} is not {expected}"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
mod retail {
    use super::*;

    /// Answer 366, e. 183997 is a mastery spell with the coefficient 1.5.
    #[test]
    fn a_mastery_spell_adds_the_mastery_of_the_player() {
        let mut unit = SimState::default().player;
        unit.stats.mastery_rating = 1_300;
        let key = AmountKey::Effect(183997, 1);
        assert_eq!(limits_of(key, 's', player(90), &unit), (0.0, 0.0));
        let power = Power {
            player: &unit,
            has_modifiers: true,
            pet: None,
        };
        assert_eq!(
            amount(key, 's', player(90), power, None),
            Some((15.0, 15.0))
        );
    }

    /// Clean room answer 322, F1. The average is not rounded.
    #[test]
    fn an_expected_amount_follows_the_level_of_the_player() {
        assert_eq!(limits(16629, player(90)), (74_931.0, 96_340.0));
    }

    /// Answer 322, F2: the limits 1 and 0 give level 0, which has no row in the curve: factor 1.
    #[test]
    fn a_maximum_level_of_zero_gives_the_same_amount_at_each_level() {
        for level in [1, 60, 90] {
            assert_eq!(limits(390580, player(level)), (51.0, 69.0));
        }
    }

    /// Answer 322, B1: only a level from 1 to 123 replaces the level of the player.
    #[test]
    fn a_low_item_level_replaces_the_level_of_the_player() {
        let at_item = |level| limits(16629, item(level, ItemKind::Weapon));
        assert_eq!(at_item(50), limits(16629, player(50)));
        assert_eq!(at_item(124), limits(16629, player(90)));
        assert_ne!(at_item(50), at_item(124));
    }

    /// Answer 355, 2c: 133651 has the variance 0.1. The second step is for `$m` and `$M` only.
    #[test]
    fn the_second_variance_makes_the_two_limits_wider() {
        let unit = SimState::default().player;
        let of = |letter, has_modifiers| {
            let power = Power {
                player: &unit,
                has_modifiers,
                pet: None,
            };
            amount(
                AmountKey::Effect(133651, 1),
                letter,
                player(90),
                power,
                None,
            )
            .expect("amount")
        };
        let (low, high) = of('s', true);
        let step = low * 0.05;
        assert!(step > 0.0);
        assert_near(of('m', true).0, low - step);
        assert_near(of('M', true).1, high + step);
        // Answer 362, a3: not for a link or for the aura of another unit.
        let (low, high) = of('s', false);
        assert_eq!(of('m', false).0, low);
        assert_eq!(of('M', false).1, high);
    }

    /// Answer 322, D: the row stops at level 20.
    #[test]
    fn a_coefficient_uses_the_level_of_the_player_up_to_the_maximum() {
        let (low, high) = limits(15700, player(90));
        assert_near(low, 1689.1875);
        assert_near(high, 2171.8125);
        assert_eq!(limits(15700, player(20)), (low, high));
        assert!(limits(15700, player(10)).1 < low);
    }

    /// Answer 322, D: attribute bit 0x4, with the rating multiplier of the slot.
    #[test]
    fn an_item_level_amount_depends_on_the_item_and_its_slot() {
        for (level, kind, expected) in [
            (200, ItemKind::Armor, 448.511),
            (200, ItemKind::Jewelry, 541.415),
            (300, ItemKind::Armor, 853.817),
            (300, ItemKind::Jewelry, 1148.463),
        ] {
            let (low, high) = limits(5024, item(level, kind));
            assert_near(low, expected);
            assert_eq!(low, high);
        }
    }
}

#[cfg(feature = "client-mists")]
mod mists {
    use super::*;

    const FIREBALL: Fields = Fields("cast=1500,2250,20");

    /// Clean room answers 326, D and 366, e: the sign is not in the text and the fraction is cut.
    #[test]
    fn a_mastery_spell_shows_the_mastery_of_the_player() {
        let mut sim = SimState::default();
        for (rating, percent) in [(0, "0"), (1_781, "13"), (1_300, "10")] {
            sim.player.stats.mastery_rating = rating;
            let text = resolve_spell_description(&sim, 76671);
            assert_eq!(text.matches(&format!(" {percent}%")).count(), 3, "{text}");
        }
        let link = resolve_tooltip_description(&sim, 76671, true);
        assert!(!link.text.contains("10%"));
    }

    /// The mastery of a warlock, 77220, has the coefficient 3. 10 percent give the factor 1.3.
    #[test]
    fn chaos_bolt_grows_with_the_mastery_from_level_80() {
        let first_number = |level, rating| {
            let mut sim = SimState::default();
            sim.player.level = level;
            sim.player.stats.mastery_rating = rating;
            let text = resolve_spell_description(&sim, 116858);
            let (_, numbers) = text.split_once("causing ").expect("a number");
            let number = numbers
                .split(' ')
                .next()
                .expect("a number")
                .replace(',', "");
            number.parse::<f64>().expect("a number")
        };
        assert_eq!(first_number(79, 0), first_number(79, 1_300));
        let factor = first_number(90, 1_300) / first_number(90, 0);
        assert!((factor - 1.3).abs() < 0.001, "{factor}");
    }

    #[test]
    fn a_shown_mastery_is_rounded_before_it_is_cut() {
        let key = (1..)
            .map(AmountKey::Number)
            .find(|key| {
                key.row()
                    .expect("a mastery row")
                    .1
                    .text("mastery")
                    .is_some()
            })
            .expect("a mastery row");
        assert_eq!(shown_limits(key, (30.997, -30.99)), (31.0, -30.992_188));
        assert_eq!(
            shown_limits(AmountKey::Number(1), (30.997, 30.99)),
            (30.997, 30.99)
        );
    }

    /// Clean room answer 323, A3.
    #[test]
    fn the_low_level_factor_follows_the_cast_time() {
        for (level, expected) in [(1, 0.666_667), (10, 0.824_444), (20, 1.0), (90, 1.0)] {
            assert_near(low_level_factor(FIREBALL, level), expected);
        }
        assert_eq!(low_level_factor(Fields("coefficient=1"), 1), 1.0);
    }

    /// Clean room answer 323, A3: the row of Word of Glory (130551).
    #[test]
    fn the_second_low_level_factor_ends_at_its_last_level() {
        let word_of_glory = Fields("nerf=0.25 nerf_level=80");
        for (level, expected) in [
            (1, 0.25),
            (40, 0.620_253),
            (79, 0.990_506),
            (80, 1.0),
            (90, 1.0),
        ] {
            assert_near(nerf_factor(word_of_glory, level), expected);
        }
        assert_eq!(nerf_factor(FIREBALL, 1), 1.0);
    }

    /// Frostbolt (116) has a row; Living Bomb (44457) has no cast time, 6 has no `SpellScaling` row.
    #[test]
    fn the_cost_finds_the_factor_of_a_spell() {
        assert_near(cast_time_factor(133, 10), 0.824_444);
        assert_near(cast_time_factor(116, 1), 0.75);
        for spell_id in [6, 44457] {
            assert_eq!(cast_time_factor(spell_id, 1), 1.0);
        }
    }

    /// Clean room answer 106, item 2. The `SpellCastTimes` row of Shadow Bolt (686) has 1700.
    #[test]
    fn the_cast_time_grows_up_to_its_last_level() {
        for (level, expected) in [(1, 1500), (10, 1855), (20, 2250), (90, 2250)] {
            assert_eq!(growing_cast_time_ms(133, level), Some(expected), "{level}");
        }
        assert_eq!(growing_cast_time_ms(686, 90), Some(2500));
        assert_eq!(growing_cast_time_ms(44457, 1), None);
    }

    #[test]
    fn a_fireball_grows_with_the_level_of_the_player() {
        assert_eq!(limits(133, player(1)), (10.0, 12.0));
        assert_eq!(limits(133, player(10)), (37.0, 45.0));
        assert_eq!(limits(133, player(90)), (1374.0, 1748.0));
    }

    /// Answer 323: effect 0 of Exorcism (879) at level 90.
    #[test]
    fn half_the_spread_is_cut_to_a_whole_number() {
        let fields = Fields("variance=0.11");
        assert_eq!(mists_spread(1141.926 * 6.095, fields), (6578.0, 7342.0));
    }

    /// The budget of item level 463 is 1710.
    #[test]
    fn an_item_level_amount_uses_the_budget_of_the_item() {
        assert_eq!(curve_value("Superior_0", 463), Some(1710.0));
        let at_item = |level| limits(7617, item(level, ItemKind::Weapon));
        assert_eq!(at_item(28), (81.0, 133.0));
        assert_eq!(at_item(463), (9162.0, 15_268.0));
    }
}

#[cfg(feature = "client-wowforever")]
mod forever {
    use super::*;

    /// Clean room answer 322, C: 0.2 for each level after the first, up to level 5.
    #[test]
    fn an_amount_per_level_grows_up_to_the_maximum_level() {
        assert_eq!(limits(133, player(1)), (14.0, 22.0));
        let (low, high) = limits(133, player(60));
        assert_near(low, 14.8);
        assert_near(high, 22.8);
        assert_eq!(limits(133, player(5)), (low, high));
    }

    /// Answer 360, e10: Flash of Light (19750) stops at level 25. 0.429 of the spell power 100 is 42.9.
    #[test]
    fn the_bonus_of_a_low_rank_gets_smaller() {
        let key = row_of_text(19750);
        let mut unit = SimState::default().player;
        unit.stats.intellect = 100.0;
        for (level, bonus) in [(25, 42.9), (37, 42.9), (40, 36.465), (55, 4.29), (60, 4.29)] {
            unit.level = level;
            let levels = player(level as u32);
            let low = |has_modifiers| {
                let power = Power {
                    player: &unit,
                    has_modifiers,
                    pet: None,
                };
                amount(key, 's', levels, power, None).expect("amount").0
            };
            assert_near(low(true) - low(false), bonus);
        }
    }
}

/// Answer 360, f. The amounts have the coefficient 0.5: the player has 1000 of spell power, the pet 40.
#[test]
fn a_pet_spell_has_the_power_of_the_pet() {
    let mut player = SimState::default().player;
    player.stats.intellect = 1000.0;
    let bonus = |fields, pet| {
        let power = Power {
            player: &player,
            has_modifiers: true,
            pet,
        };
        power_bonus(Fields(fields), power)
    };
    let (own, of_pet) = match ACTIVE {
        ClientProfile::Mists => (500.0, 0.0),
        _ if HAS_POWER_BONUS => (500.0, 20.0),
        _ => (0.0, 0.0),
    };
    let fire = "sp=0.5 schools=4";
    assert_eq!(bonus(fire, None), own);
    assert_eq!(bonus(fire, Some(40.0)), of_pet);
    assert_eq!(bonus("sp=0.5 schools=1", Some(40.0)), 0.0);
}

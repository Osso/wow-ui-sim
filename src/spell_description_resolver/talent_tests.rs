//! The amounts of a talent by rank (clean room answers 440 and 441).

use super::*;

fn at_rank(spell_id: u32, definition: u32, rank: u32, own_text: &str) -> String {
    let talent = TalentRank { definition, rank };
    resolve_trait_description(&SimState::default(), spell_id, talent, own_text).text
}

#[track_caller]
fn assert_part(text: &str, part: &str) {
    assert!(text.contains(part), "{part:?} is not in {text:?}");
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
mod retail {
    use super::*;

    /// 391142 has the values 500 and 10 without a talent.
    #[test]
    fn a_rank_sets_the_amounts() {
        let parts = [
            ("deal 5% additional", "0.5 sec"),
            ("deal 10% additional", "1.0 sec"),
        ];
        for (rank, (damage, duration)) in (1..).zip(parts) {
            let text = at_rank(391_142, 107_438, rank, "");
            assert_part(&text, damage);
            assert_part(&text, duration);
        }
        let without = resolve_spell_description(&SimState::default(), 391_142);
        assert_part(&without, "deal 10% additional");
        assert_part(&without, "0.5 sec");
    }

    /// 383341 has 5; the points are at the ranks 0 and 2. `$s` cuts 7.5.
    #[test]
    fn a_rank_multiplies_the_amount() {
        assert_part(&at_rank(383_341, 117_325, 1, ""), "increased by 7% and");
        assert_part(&at_rank(383_341, 117_325, 2, ""), "increased by 10% and");
    }

    /// Answer 441: the curve gives 197/99 and 392/99.
    #[test]
    fn a_bezier_curve_multiplies_the_amount() {
        for (rank, part) in [
            (1, "inflicts 1.99% increased"),
            (2, "inflicts 3.96% increased"),
        ] {
            assert_part(&at_rank(1_223_131, 134_282, rank, ""), part);
        }
    }

    /// The talent 268501 has points for its first effect, but its text names the second one. The text of 259491 names
    /// its own first effect, which gets the points of the talent.
    #[test]
    fn the_text_of_another_spell_gets_the_points_of_the_talent() {
        for (rank, damage) in [(1, "dealing 15 Nature"), (2, "dealing 30 Nature")] {
            let text = at_rank(268_501, 105_532, rank, "");
            assert_part(&text, "damage increased by 15%");
            assert_part(&text, damage);
        }
    }

    #[test]
    fn only_the_amounts_of_the_spell_of_the_text_change() {
        let own = "$s2 $378285s2 $w2 $391142s2";
        assert_eq!(at_rank(378_285, 107_442, 1, own), "0 0 0 10");
        assert_eq!(at_rank(378_285, 107_442, 2, own), "100 100 0 10");
    }
}

#[cfg(feature = "client-wowforever")]
#[test]
fn each_rank_sets_the_amount() {
    for rank in 1..=5 {
        let part = format!("Agility by {}%", 3 * rank);
        assert_part(&at_rank(19_168, 134_447, rank, ""), &part);
    }
}

#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
)))]
#[test]
fn a_client_without_points_has_the_usual_text() {
    let fireball = resolve_spell_description(&SimState::default(), 133);
    assert_part(&fireball, "Fire");
    assert_eq!(at_rank(133, 107_442, 2, ""), fireball);
}

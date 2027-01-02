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

/// The simulator with committed ranks of class talents.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn learned((class, specialization): (i32, i32), node: u32, rank: u32) -> SimState {
    let mut sim = SimState::default();
    sim.player.class_index = class;
    sim.player.active_spec_index = specialization;
    let config = sim.talents.active_config_id;
    let states = &mut sim.talents.committed_config_states;
    let ranks = &mut states.entry(config).or_default().node_ranks;
    ranks.insert(node, rank);
    sim
}

/// Death's Reach adds 10 yards to the 30 of Death Grip; Flame Throwing adds yards to the 35 of Fireball by its rank.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn a_learned_talent_changes_the_range_of_a_spell() {
    use crate::spell_ranges::{info_range, player_range};
    let (class, node, spell, wanted): (_, _, _, &[u16]) = if cfg!(feature = "client-wowforever") {
        ((8, 2), 105_793, 133, &[35, 38, 41])
    } else {
        ((6, 1), 76_064, 49_576, &[30, 40])
    };
    for (rank, yards) in (0..).zip(wanted) {
        let sim = learned(class, node, rank);
        assert_eq!(player_range(&sim, spell).hostile.maximum, *yards, "{rank}");
        assert_eq!(info_range(&sim, spell), (0.0, f32::from(*yards)), "{rank}");
        assert_eq!(
            resolve_text(&Reader::new(&sim), spell, "$r"),
            yards.to_string()
        );
    }
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
mod retail {
    use super::*;

    const PROTECTION: (i32, i32) = (2, 2);

    fn in_tooltip(sim: &SimState, spell_id: u32, text: &str) -> String {
        let reader = Reader {
            talents: Talents::Learned,
            ..Reader::new(sim)
        };
        resolve_text(&reader, spell_id, text)
    }

    /// Only the tooltip has the amounts of the learned rank (answer 440, d). Without a rank it has the usual ones.
    #[test]
    fn the_tooltip_of_a_spell_has_the_amounts_of_its_learned_talent() {
        for (rank, part) in [(0, "deal 10%"), (1, "deal 5%"), (2, "deal 10%")] {
            let sim = learned(PROTECTION, 81_471, rank);
            assert_part(
                &resolve_tooltip_description(&sim, 391_142, false).text,
                part,
            );
            assert_part(&resolve_tooltip_description(&sim, 391_142, true).text, part);
            assert_part(&resolve_spell_description(&sim, 391_142), "deal 10%");
        }
    }

    /// The variable of Avenger's Shield names the effect of Tyr's Enforcer.
    #[test]
    fn a_learned_talent_changes_the_texts_of_other_spells() {
        let text = "${100*(1+($378285s2/100))} $378285s2";
        let at = |rank| in_tooltip(&learned(PROTECTION, 81_474, rank), 31_935, text);
        assert_eq!([at(1), at(2)], ["100 0", "200 100"]);
        assert_eq!(
            in_tooltip(&learned(PROTECTION, 81_474, 2), 378_285, "$w2"),
            "0"
        );
    }

    /// The other specializations do not have the node, and a staged rank does not count.
    #[test]
    fn only_a_committed_talent_of_the_player_counts() {
        let holy = learned((2, 1), 81_474, 2);
        assert_eq!(in_tooltip(&holy, 31_935, "$378285s2"), "0");
        let mut staged = learned(PROTECTION, 81_474, 1);
        staged.talents.set_node_rank(81_474, 2);
        assert_eq!(in_tooltip(&staged, 31_935, "$378285s2"), "0");
    }

    /// The node 110418 has three entries with 1, 2 and 1 ranks. The second one has 20 and 40; its spell has 10.
    #[test]
    fn the_ranks_of_a_node_go_through_its_entries() {
        for (rank, amount) in [(1, "10"), (2, "20"), (3, "40"), (4, "40")] {
            let sim = learned(PROTECTION, 110_418, rank);
            assert_eq!(in_tooltip(&sim, 31_935, "$1267211s1"), amount, "{rank}");
        }
    }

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
        let hunter = learned((3, 1), 104_982, rank);
        assert_part(
            &resolve_tooltip_description(&hunter, 19_168, false).text,
            &part,
        );
        assert_part(
            &resolve_spell_description(&hunter, 19_168),
            "Agility by 15%",
        );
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

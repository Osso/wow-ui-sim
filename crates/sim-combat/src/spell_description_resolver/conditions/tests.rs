use super::super::ShownAura;
use super::super::tests::{aura, own_aura};
use super::*;
use crate::lua_api::state::EquippedItem;
use sim_data_profile::spell_table;

const KNOWN: u32 = 4_000_001;
const OTHER: u32 = 4_000_002;

fn check(sim: &SimState, cases: &[(&str, bool)]) {
    for (condition, want) in cases {
        assert_eq!(holds(&Reader::new(sim), condition), *want, "{condition}");
    }
}

fn knows_one_spell() -> SimState {
    let mut sim = SimState::default();
    sim.known_spells.insert(KNOWN);
    sim
}

#[test]
fn an_operator_has_all_the_rest_on_its_right_side() {
    check(
        &knows_one_spell(),
        &[
            ("s4000001", true),
            ("S4000001", true),
            ("$s4000001", true),
            ("s4000002", false),
            ("!s4000001", false),
            ("s4000002&s4000001|s4000001", false),
            ("(s4000002&s4000001)|s4000001", true),
            ("s4000001|s4000001&s4000002", true),
            ("s4000001&(s4000002|s4000001)", true),
            ("!(s4000001&s4000002)", true),
            ("!s4000002&s4000001", true),
            ("s4000001|((s4000002|s4000002)&!s4000001)", true),
        ],
    );
}

#[test]
fn an_unknown_condition_is_false() {
    let conditions = [
        "", "333", "x123", "pc96341", "e1", "j1g", "p7", "ws1", "we1", "$s1>0", "$m1!=0",
    ];
    check(
        &knows_one_spell(),
        &conditions.map(|condition| (condition, false)),
    );
    check(&knows_one_spell(), &[("!e1", true), ("!j1g", true)]);
}

/// The specialization is a place in the class of the player and not a class.
#[test]
fn a_specialization_is_not_a_class() {
    let mut sim = SimState::default();
    let class = sim.player.class_index as u32;
    for spec in specializations::specs_for_class(class) {
        sim.player.active_spec_index = spec.order_index as i32 + 1;
        for number in 1..=4 {
            let reader = Reader::new(&sim);
            let want = number == spec.order_index + 1;
            assert_eq!(holds(&reader, &format!("c{number}")), want, "{number}");
        }
        check(&sim, &[("c0", spec.order_index == 4)]);
    }
    sim.player.active_spec_index = 0;
    check(&sim, &[("c0", true), ("c1", false), ("c2", false)]);
}

#[test]
fn a_condition_reads_the_state_of_the_player() {
    let mut sim = SimState::default();
    sim.player.level = 25;
    sim.player_xp.is_max_level = false;
    sim.world.instance_difficulty = 16;
    sim.player.race_index = race_of("Horde");
    let levels = [
        ("$pl>=25", true),
        ("$PL<25", false),
        ("$pl<>25", false),
        ("30 > $pl", true),
    ];
    check(&sim, &levels);
    check(&sim, &[("fac", true), ("FAC=", true), ("ml", false)]);
    check(&sim, &[("diff16,15", true), ("diff15", false)]);
    check(&sim, &[("q4000001", false), ("v4000001", false)]);
    sim.quest_log_entries
        .completed_quest_ids
        .insert(KNOWN as i32);
    sim.world.earned_achievements.insert(KNOWN as i32);
    sim.player_xp.is_max_level = true;
    sim.player.race_index = race_of("Alliance");
    check(&sim, &[("q4000001", true), ("v4000001", true)]);
    check(&sim, &[("fac", false), ("ml", true)]);
}

fn race_of(faction: &str) -> usize {
    let mut races = crate::lua_api::game_data::RACE_DATA.iter();
    races.position(|row| row.2 == faction).expect("a race")
}

#[test]
fn a_known_spell_is_an_aura_only_if_it_is_passive() {
    let table = spell_table::client_table();
    let is_passive = |id: &u32| {
        table
            .row(*id)
            .is_some_and(|row| row.has(SpellFlag::Passive))
    };
    let passive = (1..500_000).find(is_passive).expect("a passive spell");
    let mut sim = knows_one_spell();
    sim.known_spells.insert(passive);
    let reader = Reader::new(&sim);
    assert!(holds(&reader, &format!("a{passive}")));
    assert!(!holds(&reader, &format!("a{KNOWN}")));
    assert!(!holds(&reader, &format!("a{OTHER}")));
}

/// 137010 is a hidden passive spell of Guardian (104), the third specialization of the druid.
#[cfg(any(feature = "retail-12-1-5", feature = "client-mists"))]
#[test]
fn a_passive_spell_of_the_specialization_is_an_aura_and_not_a_known_spell() {
    const GUARDIAN: i32 = 3;
    let mut sim = SimState::default();
    sim.player.class_index = 11;
    for place in 1..=4 {
        sim.player.active_spec_index = place;
        check(&sim, &[("a137010", place == GUARDIAN), ("s137010", false)]);
    }
    sim.player.class_index = 2;
    sim.player.active_spec_index = GUARDIAN;
    check(&sim, &[("a137010", false)]);
}

/// 137009 is a hidden passive spell of the druid (11), 137047 one of the warrior. The text is of Retail 228450.
#[cfg(any(feature = "retail-12-1-5", feature = "client-mists"))]
#[test]
fn a_hidden_passive_spell_of_the_class_is_an_aura_and_not_a_known_spell() {
    let text = "maximum $?a137009[Mana, Rage, and Energy]?a137047[Rage][resource] by";
    for (class, shown) in [
        (11, "maximum Mana, Rage, and Energy by"),
        (1, "maximum Rage by"),
        (3, "maximum resource by"),
    ] {
        let mut sim = SimState::default();
        sim.player.class_index = class;
        check(&sim, &[("a137009", class == 11), ("s137009", false)]);
        check_text(text, &[(sim, shown)]);
    }
}

#[test]
fn an_amount_of_an_aura_is_known_only_in_its_text() {
    let sim = SimState::default();
    let points = [-5.0, 3.0];
    let aura = Reader {
        aura: Some(ShownAura {
            points: Some(&points),
            ..own_aura(498)
        }),
        ..Reader::new(&sim)
    };
    for (condition, want) in [
        ("$w1<0", true),
        ("w2>0", true),
        ("{$w2>4}", false),
        ("$w1>-9", true),
    ] {
        assert_eq!(holds(&aura, condition), want, "{condition}");
        assert!(!holds(&Reader::new(&sim), condition), "{condition}");
    }
}

#[test]
fn the_damage_of_the_off_hand_is_0_without_a_weapon() {
    let mut sim = SimState::default();
    sim.player.equipped_items.clear();
    check(&sim, &[("$owb==0", true)]);
    let mace = EquippedItem::new(2848);
    sim.player.equipped_items.insert(17, mace);
    check(&sim, &[("$owb==0", false), ("$owb>0", true)]);
}

#[test]
fn the_first_true_condition_selects_the_text() {
    let sim = knows_one_spell();
    let reader = Reader::new(&sim);
    for (text, want) in [
        ("A $?s4000002[x]?s4000001[y][z].", "A y."),
        ("A $?s4000001[x]?s4000001[y][z].", "A x."),
        ("A $?s4000002[x]?x1[y][z] $?s4000001[q][].", "A z q."),
        ("A $?s4000001[$? s1 b][q].", "A s1 b."),
        ("A $#?s4000002[x][$#?s4000001[y[1]][z]].", "A y[1]."),
    ] {
        assert_eq!(select_branches(&reader, text), want, "{text}");
    }
}

/// A player with the specialization `place` and with the auras.
fn player_with(place: i32, auras: &[i32]) -> SimState {
    let mut sim = SimState::default();
    sim.player.active_spec_index = place;
    sim.player.buffs = auras.iter().map(|id| aura(*id)).collect();
    sim
}

fn check_text(text: &str, cases: &[(SimState, &str)]) {
    for (sim, want) in cases {
        assert_eq!(select_branches(&Reader::new(sim), text), *want, "{text}");
    }
}

/// The texts of Retail 1250562, 434905, 165905, 378241, 441829 and 377016, with the results of answer 373.
#[test]
fn a_pair_is_anywhere_in_the_rest_of_the_text() {
    check_text(
        "Serenity$?a1246517[] [ and Holy Word: Sanctify] by $s1%.",
        &[
            (player_with(1, &[1_246_517]), "Serenity by $s1%."),
            (
                player_with(1, &[]),
                "Serenity and Holy Word: Sanctify by $s1%.",
            ),
        ],
    );
    check_text(
        "grants $?a137008][$s3 charges of Bone Shield][Killing Machine].",
        &[
            (
                player_with(1, &[137_008]),
                "grants $s3 charges of Bone Shield.",
            ),
            (player_with(1, &[]), "grants Killing Machine."),
        ],
    );
    check_text(
        "your $?s105593][Fist][Hammer] of Justice",
        &[(player_with(1, &[]), "your Hammer of Justice")],
    );
}

#[test]
fn a_condition_behind_a_space_or_a_dollar_is_not_tested() {
    check_text(
        "A$?c1[ first][ other].",
        &[
            (player_with(1, &[]), "A first."),
            (player_with(3, &[]), "A other."),
        ],
    );
    let both = "Bolt, Chain Lightning, and Storm Elemental by";
    // Forever has only one specialization for each class.
    let third = if cfg!(feature = "client-wowforever") {
        both
    } else {
        "Bolt and Chain Lightning by"
    };
    check_text(
        "Bolt$?c3[ and Chain Lightning] ?c1[, Chain Lightning, and Storm Elemental] by",
        &[
            (player_with(3, &[]), third),
            (player_with(1, &[]), both),
            (player_with(2, &[]), both),
        ],
    );
    check_text(
        "Every $?a137010[Maul]$?a137011[attack that] you cast by $?a137010[1][2] sec",
        &[
            (player_with(1, &[137_010]), "Every Maul you cast by 1 sec"),
            (player_with(1, &[]), "Every attack that you cast by 2 sec"),
        ],
    );
    let ranges = "of $?(C1|C3)[Crusader Strike]$?C2[Hammer of the Righteous]$?C3[, Templar's Verdict, ]\
                  $?s96231[, Rebuke,] and";
    check_text(
        ranges,
        &[(player_with(1, &[]), "of Crusader Strike, Rebuke, and")],
    );
    #[cfg(not(feature = "client-wowforever"))]
    check_text(
        ranges,
        &[
            (
                player_with(2, &[]),
                "of Hammer of the Righteous, Rebuke, and",
            ),
            (
                player_with(3, &[]),
                "of Crusader Strike, Templar's Verdict,  and",
            ),
        ],
    );
}

/// The texts of Retail 369841, 401678, 11328, 448457 and 304375.
#[test]
fn a_condition_without_all_pairs_loses_only_its_mark() {
    for (text, want) in [
        ("by $s2%.$?c1", "by $s2%.c1"),
        ("$?|CFF20ff20Moving $s1", "|CFF20ff20Moving $s1"),
        ("by $?$s1 for $d.", "by $s1 for $d."),
        ("for $???d. This", "for ??d. This"),
        ("$? s96231[, Rebuke,] and", "s96231[, Rebuke,] and"),
        (
            "enemies: $?a137005[$@spelldesc303824]?a212611[$@spelldesc303897]",
            "enemies: a137005[$@spelldesc303824]?a212611[$@spelldesc303897]",
        ),
    ] {
        check_text(text, &[(player_with(1, &[137_005]), want)]);
    }
}

/// The condition asks for an effect of the shown aura, counted from 0. INFERRED.
#[test]
fn an_effect_condition_reads_the_shown_aura() {
    let sim = SimState::default();
    let points = [10.0, 0.0, -5.0];
    let aura = ShownAura {
        points: Some(&points),
        ..super::super::tests::own_aura(774)
    };
    let reader = Reader {
        aura: Some(aura),
        ..Reader::new(&sim)
    };
    for (condition, want) in [
        ("e0", true),
        ("e1", false),
        ("e2", true),
        ("e3", false),
        ("!e1", true),
    ] {
        assert_eq!(holds(&reader, condition), want, "{condition}");
    }
    check(&sim, &[("e0", false)]);
    let calculated = Reader {
        aura: Some(super::super::tests::own_aura(774)),
        ..Reader::new(&sim)
    };
    assert!(!holds(&calculated, "e0"), "no supplied amounts");
}

/// The first set of the client whose pieces all exist, with a bonus for each specialization.
#[test]
fn a_set_bonus_is_a_passive_spell_of_the_player() {
    use sim_data_profile::item_set_table::item_set;
    let can_be_worn = |&id: &u32| {
        item_set(id).is_some_and(|set| {
            let exists = |&piece: &u32| sim_base::items::item_set(piece) == id;
            !set.is_legacy
                && set.pieces.iter().all(exists)
                && set.bonuses.first().is_some_and(|it| it.specialization == 0)
        })
    };
    let set = item_set((1..3000).find(can_be_worn).expect("a set")).unwrap();
    let bonus = &set.bonuses[0];
    let mut sim = SimState::default();
    sim.player.equipped_items.clear();
    for (worn, &piece) in set.pieces.iter().enumerate() {
        let is_active = worn >= usize::from(bonus.pieces);
        for condition in ["p", "$p"].map(|name| format!("{name}{}", bonus.spell)) {
            check(&sim, &[(&condition, is_active)]);
        }
        let item = EquippedItem::new(piece);
        sim.player.equipped_items.insert(worn as i32 + 1, item);
    }
}

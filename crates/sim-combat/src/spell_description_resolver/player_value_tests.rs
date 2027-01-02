//! Values of the player in `${...}` (answer 442).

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

#[cfg(feature = "retail-12-1-5")]
#[test]
fn enchant_tokens_read_the_enchant_and_its_argument_spell() {
    for level in [10, 80] {
        let sim = player(level);
        let reader = Reader::new(&sim);
        for (id, text, want) in [
            (389301, "$ec1 or $ecs1 or $EC", "8 or 8 or 8"),
            (389417, "$ec1 and $ec2s1%", "4 and 3%"),
            (389417, "${$ec2s1*2}", "6"),
            (389417, "$389301ec1, $ecx", "8, 60"),
            (391812, "$ecd or ${$ecd} sec", "20 min or 1200 sec"),
            (1233394, "$ecim", "350"),
            (1315084, "$ecix or $1233394ecim", "344 or 350"),
        ] {
            assert_eq!(resolve_text(&reader, id, text), want, "{id}: {text}");
        }
        let illusion = resolve_spell_description(&sim, 391812);
        assert!(illusion.ends_with("for 20 min."), "{illusion}");
    }
}

/// The number of `$c` is the first cost, and `$bc` the coefficient of the table (clean room answer 496, Q3).
#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_text_reads_the_power_cost_and_the_bonus_coefficient() {
    let sim = player(80);
    let reader = Reader::new(&sim);
    for (id, text, want) in [
        (155625, "costs $c energy", "costs 30 energy"),
        (0, "$155625c Energy or ${$22568c+1}", "30 Energy or 26"),
        (173184, "${$168534bc1*8}%", "15%"),
    ] {
        assert_eq!(resolve_text(&reader, id, text), want, "{id}: {text}");
    }
    assert!(expression_variable(&reader, 155625, "c1").is_none());
    for id in [115869, 117014] {
        let text = resolve_spell_description(&sim, id);
        assert!(!text.contains("${") && !text.contains("$c"), "{text}");
    }
}

/// Ferocious Bite costs energy first and then combo points. The percent cost of 115869 is the mana that it gives.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_power_cost_is_the_first_one_for_every_active_power() {
    let mut sim = player(80);
    for power_type in [0, 3, 4] {
        sim.player.power_type = power_type;
        let reader = Reader::new(&sim);
        assert_eq!(resolve_text(&reader, 22568, "$c"), "25");
        let mana: i32 = resolve_text(&reader, 115_869, "$c").parse().expect("mana");
        assert!(mana > 1, "{mana}");
    }
}

#[cfg(feature = "client-mists")]
#[test]
fn a_bonus_coefficient_is_zero() {
    let sim = player(80);
    assert_eq!(resolve_text(&Reader::new(&sim), 48165, "${$bc+1}"), "1");
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn spell_level_limits_use_the_expansion_of_the_player() {
    let mut sim = player(10);
    for (expansion, levels) in [(11, "80-90"), (10, "70-80")] {
        sim.player_expansion_level = expansion;
        let reader = Reader::new(&sim);
        let shown = resolve_text(&reader, 0, "$123ctrmin2066-$ctrmax2066");
        assert_eq!(shown, levels);
        assert!(expression_variable(&reader, 0, "ctrmax2066").is_none());
        let scroll = resolve_spell_description(&sim, 48129);
        assert!(scroll.ends_with("beyond level 49."), "{scroll}");
    }
    let reader = Reader::new(&sim);
    // A row with redirects for other rules, and an ID without a row.
    assert_eq!(
        resolve_text(&reader, 0, "$ctrmin807-$ctrmax807, $ctrmax99999999"),
        "50-60, 0"
    );
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn primary_stat_names_follow_the_specialization_then_the_class() {
    let mut sim = player(80);
    for (class, spec, name) in [
        (2, 1, "Intellect"),
        (2, 2, "Strength"),
        (2, 0, "Strength"),
        (11, 2, "Agility"),
    ] {
        sim.player.class_index = class;
        sim.player.active_spec_index = spec;
        let text = resolve_spell_description(&sim, 385416);
        assert!(text.contains(&format!("increased {name} for")), "{text}");
        let reader = Reader::new(&sim);
        assert_eq!(resolve_text(&reader, 0, "$123pri2"), format!("{name}2"));
        assert!(expression_variable(&reader, 0, "pri").is_none());
    }
}

#[test]
fn both_names_of_an_attribute_have_the_same_value_without_buffs() {
    let sim = player(10);
    for (text, shown) in [
        ("${$rap}", "300"),
        ("${$RAP}", "300"),
        ("${$sta*2}", "400"),
        ("${$STA*2}", "400"),
        ("${$str+$agi+$int-$INT}", "200"),
        ("${$mhp-$MHP}", "0"),
        ("${$oap-$OAP}", "0"),
        // INFERRED.
        ("${$pctH*100}", "100"),
    ] {
        assert_eq!(resolve_text(&Reader::new(&sim), 0, text), shown, "{text}");
    }
    let has_value = |token| parse_special_value_token(&Reader::new(&sim), token).is_some();
    for token in ["rapid", "stacks", "Ap", "Rap", "APs", "pctHeal"] {
        assert!(!has_value(token), "{token}");
    }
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

/// `$v` is the highest level of a target (clean room answer 500, 1).
#[cfg(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
#[test]
fn mind_soothe_names_the_highest_level_of_its_targets() {
    let sim = player(60);
    for (spell, level) in [(453, 40), (8192, 55), (10953, 70)] {
        let text = resolve_spell_description(&sim, spell);
        let want = format!("Humanoid targets level {level} or lower.");
        assert!(text.contains(&want), "{spell}: {text}");
    }
}

/// The first rank of Life Tap costs 1.5 health for each point of spirit, and gives no mana for it.
#[cfg(feature = "client-wrath")]
#[test]
fn wrath_life_tap_reads_the_spirit() {
    let mut sim = player(80);
    let mut amounts = |spirit| {
        sim.player.stats.spirit = spirit;
        let text = resolve_spell_description(&sim, 1454);
        text.split(' ')
            .filter_map(|word| word.parse::<i32>().ok())
            .collect::<Vec<_>>()
    };
    let without = amounts(0.0);
    assert_eq!(without.len(), 2, "{without:?}");
    assert_eq!(amounts(100.0), [without[0] + 150, without[1]]);
}

#[cfg(feature = "client-wrath")]
#[test]
fn wrath_rend_uses_the_weapon_damage_and_delay() {
    let mut sim = player(8);
    sim.player.equipped_items.clear();
    // 280 attack power / 14, times 2 seconds unarmed.
    let rend = |sim: &SimState, damage| {
        assert_eq!(
            resolve_spell_description(sim, 772),
            format!(
                "Wounds the target causing them to bleed for 25 damage plus an additional {damage} (based on weapon damage) over 15 sec."
            )
        );
    };
    rend(&sim, 40);
    // The mace adds (20 + 38) / 2 and changes the delay to 2.6 seconds.
    let mace = crate::lua_api::state::EquippedItem::new(2848);
    sim.player.equipped_items.insert(16, mace);
    rend(&sim, 81);
}

/// Revenge: 20 to 24, and a quarter of the attack power in the other stances (answer 674).
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_revenge_reads_the_attack_power_without_weapons() {
    let numbers = |level| {
        let text = resolve_spell_description(&player(level), 6572);
        let (_, rest) = text.split_once("an enemy for ").expect(&text);
        let (amounts, _) = rest
            .split_once(" damage and a high amount of threat.")
            .expect(&text);
        let (low, high) = amounts.split_once(" to ").expect(&text);
        (low.parse::<f64>().unwrap(), high.parse::<f64>().unwrap())
    };
    let part = crate::player_power::unit_attack_power(&player(20).player) * 0.25;
    let (low, high) = numbers(20);
    assert!((low - 20.0 - part).abs() <= 1.0, "{low}");
    assert!((high - 24.0 - part).abs() <= 1.0, "{high}");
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

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_flyout_texts_read_the_resistances_and_the_weapon_skills() {
    use sim_base::c_api::c_skill_info::SkillLine;
    let mut sim = player(20);
    sim.player.equipped_items.clear();
    sim.skill_info.lines = vec![SkillLine {
        id: 43,
        rank: 100,
        modifier: 5,
        ..SkillLine::default()
    }];
    let gnome = crate::lua_api::game_data::RACE_DATA
        .iter()
        .position(|race| race.1 == "Gnome");
    sim.player.race_index = gnome.unwrap();
    let reader = Reader::new(&sim);
    for (text, want) in [
        ("$RA, $RF, $RFR, $RN, $RS", "10, 0, 0, 0, 0"),
        ("${$RA*75/($PL*5)}.2%", "7.50%"),
        ("$sk43/${($PL*5)}", "100 |cff20ff20(+5)|r/100"),
        ("${$sk43+$skm43}", "105"),
        ("$sk44 and ${$sk44+1}", "$sk44 and $sk44+1${$sk44+1}"),
        ("${(100-$sgp43:0)}%, ${(100-$sgp43:15)}%", "5%, 25%"),
    ] {
        assert_eq!(
            super::resolve_text(&reader, 1_296_663, text),
            want,
            "{text}"
        );
    }
    let text = resolve_spell_description(&sim, 1_296_663);
    assert!(
        text.starts_with("You have 100 |cff20ff20(+5)|r/100 skill in "),
        "{text}"
    );
    assert!(!text.contains(['$', '{']), "{text}");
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
    let bonus = 1.0 + sim.player.versatility_percent(Rating::Versatility) / 100.0;
    let text = resolve_spell_description(&sim, 11426);
    let part = format!("absorbing {:.0} damage", 350.0 * bonus);
    assert!(text.contains(&part), "{text}");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn the_melee_critical_strike_chance_is_a_percent_value() {
    let mut sim = player(20);
    for agility in [100.0, 900.0] {
        sim.player.stats.agility = agility;
        let chance = sim.player.crit_percent(agility);
        let shown = resolve_text(&Reader::new(&sim), 0, "${100*($mcrit/100+1)}.2");
        assert_eq!(shown, format!("{:.2}", 100.0 + chance));
    }
}

/// A player whose host supplies the values of `PlayerEffectiveAttackPower`.
#[cfg(feature = "explicit-stat-inputs")]
fn player_with_attack_power() -> SimState {
    let mut sim = player(80);
    sim.player.equipped_items.clear();
    sim.player.effective_attack_power = Some(crate::lua_api::state::EffectiveAttackPower {
        main_hand: 1000.0,
        off_hand: 700.0,
        ranged: 900.0,
        base: 401.0,
        base_ranged: 300.0,
    });
    sim
}

#[cfg(feature = "explicit-stat-inputs")]
#[test]
fn an_attack_power_in_lower_case_is_the_base_value() {
    let sim = player_with_attack_power();
    for (text, shown) in [
        ("${$AP} ${$OAP} ${$RAP}", "1000 700 900"),
        ("${$ap} ${$oap}.1 ${$rap}", "401 200.5 300"),
        ("$AP $OAP $RAP $ap $oap $rap", "1000 700 900 401 200 300"),
    ] {
        assert_eq!(resolve_text(&Reader::new(&sim), 0, text), shown, "{text}");
    }
}

/// `$199552sw2` is `$199552s2`, and the definition `$CAP=...--2H, DW` ends at its `}`.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn retail_spells_read_the_attack_power_of_both_hands() {
    let mut sim = player_with_attack_power();
    let part_of = |sim: &SimState, id, part: &str| {
        let text = resolve_spell_description(sim, id);
        assert!(text.contains(part), "{id}: {text}");
    };
    // 3 * 0.2475 + 0.742.
    part_of(&sim, 188_499, "nearby enemies for 1484 Physical damage");
    // 3.52324 for each hand.
    part_of(&sim, 17364, "a total of 5989 Physical damage");
    // 0.751 less 2.5%, by 2/3 of the attack power of both hands.
    part_of(&sim, 315_341, "1 point : 830 damage");
    // `$chance=${$m1/100}.1%`: one decimal, and one `%`.
    part_of(&sim, 51462, "has a 2.0% chance");
    // Without a weapon in the off hand 0.98, else 2/3 of both hands: 0.237838.
    part_of(&sim, 114_014, "for 233 Physical damage");
    // An item without a row counts as a weapon.
    sim.player
        .equipped_items
        .insert(17, crate::lua_api::state::EquippedItem::new(u32::MAX));
    part_of(&sim, 114_014, "for 270 Physical damage");
}

/// The number between `before` and the next blank.
#[cfg(feature = "client-mists")]
fn number_behind(text: &str, before: &str) -> f64 {
    let (_, rest) = text.split_once(before).expect(text);
    rest.split(' ').next().unwrap().parse().expect(text)
}

#[cfg(feature = "client-mists")]
#[test]
fn mists_spells_with_an_extra_bracket_or_pct_h_have_an_amount() {
    let shown = |strength, intellect, id, before| {
        let mut sim = player(90);
        sim.player.stats.strength = strength;
        sim.player.stats.intellect = intellect;
        number_behind(&resolve_spell_description(&sim, id), before)
    };
    let grows = |id, before, by: f64| {
        let more = shown(10_100.0, 10_100.0, id, before) - shown(100.0, 100.0, id, before);
        assert!((more - by).abs() < 2.0, "{id}: {more}");
    };
    // The attack power is 10000 more: `(($AP*0.1375)*$<mult>))`.
    grows(121_411, "5 points: ", 1375.0);
    // The spell power is 10000 more: `$SP*0.571*$pctH`.
    grows(33076, "heals them for ", 5710.0);
}

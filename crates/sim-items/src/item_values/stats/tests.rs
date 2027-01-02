use super::*;
use crate::item_values::Tone;
use crate::lua_api::SimState;

/// The lines of the item at its own level; "(green)" and "(grey)" follow a line that is not white.
#[cfg(not(feature = "retail-12-1-5"))]
fn lines_of(sim: &SimState, id: u32) -> Vec<String> {
    lines_with_binding(sim, id, false)
}

fn lines_with_binding(sim: &SimState, id: u32, is_bound: bool) -> Vec<String> {
    let item = sim.item_info(id).expect("an item of the client");
    stat_lines(sim, id, item, is_bound)
        .into_iter()
        .chain(equip_stat_lines(sim, id, item))
        .map(|line| match line.tone {
            Tone::White => line.left,
            Tone::Green => format!("{} (green)", line.left),
            Tone::Grey => format!("{} (grey)", line.left),
        })
        .collect()
}

#[cfg(not(any(feature = "client-wrath", feature = "retail-12-1-5")))]
#[test]
fn thunderfury_has_the_stats_of_its_row() {
    let lines = lines_of(&SimState::default(), 19019);
    let is_row_resistance = cfg!(any(feature = "client-era", feature = "client-anniversary"));
    let expected = [
        "+5 Agility",
        "+8 Stamina",
        "+8 Fire Resistance",
        "+9 Nature Resistance",
    ];
    // Era has the resistances in columns of their own.
    assert_eq!(lines, expected[..if is_row_resistance { 2 } else { 4 }]);
}

#[cfg(feature = "client-wrath")]
#[test]
fn ratings_of_wrath_are_effects() {
    assert_eq!(
        lines_of(&SimState::default(), 50730),
        [
            "+198 Strength",
            "+222 Stamina",
            "Equip: Improves critical strike rating by 122. (green)",
            "Equip: Increases your expertise rating by 114. (green)",
        ]
    );
}

#[cfg(feature = "client-mists")]
#[test]
fn mists_has_the_numbers_of_the_row_and_calculates_them_for_other_levels() {
    let sim = SimState::default();
    sim.cvars.set_temporary("breakUpLargeNumbers", "1");
    assert_eq!(
        lines_of(&sim, 86891),
        [
            "+924 Strength",
            "+1,626 Stamina",
            "+654 Dodge (green)",
            "+624 Mastery (green)",
        ]
    );
    let item = sim.item_info(86891).expect("the item");
    let higher = item_stats(86891, item, item.item_level + 8);
    assert!(higher[0].amount > 1_626, "{higher:?}");
}

/// The row of a Mists item has the finished numbers, so it proves the calculation.
#[cfg(feature = "client-mists")]
#[test]
fn the_calculation_gives_the_numbers_of_the_rows() {
    let (mut equal, mut all) = (0, 0);
    for id in 1..120_000 {
        let Some(item) = get_item(id).filter(|item| item.item_level >= 400) else {
            continue;
        };
        for stat in client_table().stats(id).filter(|stat| stat.amount > 0) {
            all += 1;
            let amount = calculated(&stat, item, item.item_level.into());
            equal += usize::from(amount == stat.amount);
        }
    }
    assert!(all > 40_000, "{all}");
    assert!(equal * 1000 >= all * 995, "{equal} of {all}");
}

/// The numbers of Wowhead for the item levels 77 and 80 (read on 2026-12-31).
#[cfg(feature = "retail-12-1-5")]
#[test]
fn retail_calculates_the_numbers_from_the_level() {
    let sim = SimState::default();
    let amounts = |id, level| -> Vec<(u8, i32)> {
        let item = sim.item_info(id).expect("the item");
        let stats = item_stats(id, item, level);
        stats.iter().map(|stat| (stat.kind, stat.amount)).collect()
    };
    let fyralath = [(4, 17), (STAMINA, 26), (36, 22), (32, 13)];
    assert_eq!(amounts(206448, 77), fyralath);
    assert_eq!(amounts(212449, 80), [(72, 17)]);
}

/// The attributes of 206448 (strength) and 212449 (agility or strength), without their amounts.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn the_attributes_of_other_specializations_are_grey_and_last() {
    let mut sim = SimState::default();
    let mut attributes = |class, id, is_bound| -> Vec<String> {
        sim.player.class_index = class;
        sim.player.active_spec_index = 1;
        let lines = lines_with_binding(&sim, id, is_bound);
        let names = lines.iter().enumerate().filter_map(|(place, line)| {
            let (_, name) = line.split_once(' ')?;
            let is_attribute = ["Strength", "Agility", "Intellect"]
                .iter()
                .any(|attribute| name.starts_with(attribute));
            assert!(!name.ends_with("(grey)") || place + 2 >= lines.len());
            is_attribute.then(|| name.to_owned())
        });
        names.collect()
    };
    let (warrior, rogue, mage) = (1, 4, 8);
    assert_eq!(attributes(warrior, 206448, false), ["Strength"]);
    assert_eq!(attributes(rogue, 206448, false), ["Strength (grey)"]);
    assert_eq!(
        attributes(warrior, 212449, false),
        ["Strength", "Agility (grey)"]
    );
    assert_eq!(
        attributes(rogue, 212449, false),
        ["Agility", "Strength (grey)"]
    );
    assert_eq!(
        attributes(mage, 212449, false),
        ["Strength (grey)", "Agility (grey)"]
    );
    // No specialization of a rogue uses strength.
    assert_eq!(attributes(rogue, 212449, true), ["Agility"]);
}

/// Two accessories with the levels and numbers of Wowhead (read on 2027-01-01), and a tool. The
/// lines are those of the plain item, which has a lower level.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn profession_equipment_has_stats() {
    let sim = SimState::default();
    let amounts = |id, level| -> Vec<(u8, i32)> {
        let item = sim.item_info(id).expect("the item");
        let stats = item_stats(id, item, level);
        stats.iter().map(|stat| (stat.kind, stat.amount)).collect()
    };
    assert_eq!(amounts(237948, 180), [(76, 23), (80, 23)]);
    assert_eq!(amounts(244630, 206), [(76, 25), (80, 38)]);
    assert_eq!(
        lines_with_binding(&sim, 237948, false),
        ["+11 Resourcefulness (green)", "+11 Crafting Speed (green)"]
    );
    assert!(matches!(amounts(245775, 180)[..], [(24, 1..)]));
}

/// The texts of the Forever tooltips of Wowhead (read on 2027-01-01).
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_has_sentences_for_the_other_stats() {
    let sim = SimState::default();
    for (id, text) in [
        (
            7049,
            "Equip: Increases healing done by up to 15 and damage done by up to 5 for all magical spells and effects.",
        ),
        (
            3854,
            "Equip: Improves your chance to get a critical strike by 1.0%.",
        ),
        (
            4130,
            "Equip: Increases your chance to Dodge an attack by 1.0%.",
        ),
        (
            12639,
            "Equip: Increases your chance to Parry an attack by 1.0%.",
        ),
        (
            4975,
            "Equip: Increases your chance to Block attacks with a shield by 1.0%.",
        ),
        (12624, "Equip: Improves your chance to hit by 1.0%."),
        (
            12624,
            "Equip: Increases damage and healing done by magical spells and effects by up to 11.",
        ),
        (
            13716,
            "Equip: Increases your attack speed and casting speed by 10.0%.",
        ),
        (
            2907,
            "Equip: Reduces chance to be Dodged or Parried by 0.6%.",
        ),
        (7946, "Equip: Increased Defense +4."),
        (4262, "Equip: +6 Attack Power."),
        (21189, "Equip: +4 Weapon Damage."),
        (
            7386,
            "Equip: Increases damage done by Nature spells and effects by up to 9.",
        ),
        (7951, "Equip: Increased Daggers +4."),
        (7349, "Equip: Increased Herbalism +5."),
        (10696, "Equip: +15 Attack Power against Demons."),
        (16444, "Equip: Your spells pierce 3 Magical Resistance."),
    ] {
        let lines = lines_of(&sim, id);
        assert!(
            lines.contains(&format!("{text} (green)")),
            "{id}: {lines:#?}"
        );
    }
    assert_eq!(lines_of(&sim, 5459), ["+10 Armor"]);
    assert_eq!(
        lines_of(&sim, 12252),
        ["+100 Armor", "+6 to All Resistances"]
    );
    assert_eq!(lines_of(&sim, 2944)[0], "-3 Stamina");
    let parry = "Equip: Decreases your chance to Parry an attack by 1.0%. (green)";
    assert_eq!(lines_of(&sim, 7348)[0], parry);
}

/// A missing client string stops the program, so each type of the items must have one.
#[cfg(feature = "client-wowforever")]
#[test]
fn each_stat_type_of_forever_has_its_texts() {
    for kind in (12..=15).chain(31..=32).chain(36..=39).chain(41..=48) {
        assert!(forever::is_equip_sentence(kind), "{kind}");
    }
    for kind in 0..=140 {
        for amount in [3, -3] {
            forever::equip_sentences(&[ItemStat { kind, amount }]);
            forever::white_line(ItemStat { kind, amount });
        }
    }
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_bonus_list_adds_to_the_stats_of_the_row() {
    let sim = SimState::default();
    let item = sim.item_info(206448).expect("the item");
    let mut changed = item.clone();
    let free = changed
        .stat_percent_editor
        .iter()
        .position(|&percent| percent == 0);
    let free = free.expect("a free place");
    changed.stat_modifier_bonus_stat[free] = 61;
    changed.stat_percent_editor[free] = 1000;
    let (old, new) = (
        item_stats(206448, item, 77),
        item_stats(206448, &changed, 77),
    );
    assert_eq!(new[..old.len()], old);
    assert_eq!(new[old.len()].kind, 61);
    assert!(new[old.len()].amount > 0);
}

/// Clean room answer 661, 11.
#[cfg(modern_retail_api)]
#[test]
fn the_stat_types_have_the_order_of_the_client() {
    let mut kinds = [75, 6, 50, 32, 51, 7, 71, 5, 3, 4];
    kinds.sort_by_key(|&kind| order::walk_place(kind));
    let expected = if cfg!(feature = "client-wowforever") {
        [4, 3, 7, 5, 71, 6, 50, 51, 32, 75]
    } else {
        [4, 3, 5, 71, 7, 32, 51, 50, 6, 75]
    };
    assert_eq!(kinds, expected);
}

use super::*;
use crate::item_values::Tone;
use crate::lua_api::SimState;

/// The lines of the item at its own level; "(green)" and "(grey)" follow a line that is not white.
fn lines_of(sim: &SimState, id: u32) -> Vec<String> {
    let item = sim.item_info(id).expect("an item of the client");
    stat_lines(sim, id, item)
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

/// 206448 has strength, and 212449 has agility or strength.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_primary_stat_of_another_specialization_is_grey() {
    let mut sim = SimState::default();
    for (class, strength, either) in [
        (1, "Strength", "Strength"),
        (4, "Strength (grey)", "Agility"),
        (8, "Strength (grey)", "Agility or Strength (grey)"),
    ] {
        sim.player.class_index = class;
        sim.player.active_spec_index = 1;
        let first = |id| lines_of(&sim, id).remove(0);
        assert!(first(206448).ends_with(&format!(" {strength}")), "{class}");
        assert!(first(212449).ends_with(&format!(" {either}")), "{class}");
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

use super::*;
use crate::lua_api::SimState;

/// The lines of the item at the level, "left | right"; a green line has "(green)".
fn lines_at(id: u32, level: Option<u16>) -> Vec<String> {
    let sim = SimState::default();
    sim.cvars.set_temporary("breakUpLargeNumbers", "1");
    let item = sim.item_info(id).expect("an item of the client");
    let values = item_values(id, item, level.unwrap_or(item.item_level));
    damage_and_armor_lines(&sim, &values)
        .into_iter()
        .map(|line| match line.right {
            Some(right) => format!("{} | {right}", line.left),
            None if line.tone == Tone::Green => format!("{} (green)", line.left),
            None => line.left,
        })
        .collect()
}

fn check(cases: &[(u32, &[&str])]) {
    for (id, lines) in cases {
        assert_eq!(lines_at(*id, None), *lines, "item {id}");
    }
}

/// Numbers of answer 379. Azuresong Mageblade has a minimum of 63.999996.
#[cfg(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath"
))]
#[test]
fn a_row_with_a_modifier_and_a_second_damage() {
    check(&[
        (
            17103,
            &["63 - 140 Damage | Speed 2.40", "(42.3 damage per second)"],
        ),
        (
            19019,
            &[
                "44 - 115 Damage | Speed 1.90",
                if cfg!(feature = "client-wrath") {
                    "+16 - 30 Nature Damage"
                } else {
                    "+ 16 - 30 Nature Damage"
                },
                "(53.9 damage per second)",
            ],
        ),
        (2512, &["Adds 1.5 damage per second"]),
    ]);
}

#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
#[test]
fn era_shows_the_row() {
    check(&[
        (
            7682,
            &[
                "21 - 39 Damage | Speed 1.70",
                "+ 5 - 7 Fire Damage",
                "(21.2 damage per second)",
            ],
        ),
        (17066, &["2,539 Armor"]),
    ]);
}

/// Answer 381. Naglering has only the modifier; Ardent Custodian is a weapon with armor.
#[cfg(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath"
))]
#[test]
fn the_armor_of_a_row_adds_its_modifier() {
    check(&[
        (1717, &["278 Armor (green)"]),
        (11669, &["50 Armor (green)"]),
        (6725, &["775 Armor"]),
        (
            868,
            &[
                "48 - 90 Damage | Speed 2.10",
                "(32.9 damage per second)",
                "100 Armor",
            ],
        ),
    ]);
}

/// The modifier takes all of its armor away.
#[cfg(feature = "client-wrath")]
#[test]
fn a_row_without_armor_after_the_modifier_has_no_line() {
    check(&[(6787, &[])]);
}

#[cfg(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath"
))]
#[test]
fn a_row_does_not_change_with_the_level() {
    assert_eq!(lines_at(17103, Some(1)), lines_at(17103, None));
}

/// The row of 647 has 36 to 55, and the row of 19019 has a second damage.
#[cfg(feature = "client-mists")]
#[test]
fn mists_shows_the_tables_and_no_block() {
    check(&[
        (
            647,
            &["112 - 168 Damage | Speed 2.60", "(53.8 damage per second)"],
        ),
        (
            19019,
            &["49 - 125 Damage | Speed 1.90", "(45.8 damage per second)"],
        ),
        (17066, &["2,195 Armor"]),
    ]);
    assert_eq!(lines_at(647, Some(1))[0], "18 - 28 Damage | Speed 2.60");
    assert_eq!(lines_at(647, Some(5000)), lines_at(647, Some(1000)));
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn retail_shows_the_tables_and_the_block_of_the_armor() {
    check(&[
        (
            647,
            &["14 - 24 Damage | Speed 3.60", "(5.3 damage per second)"],
        ),
        (1201, &["30 Armor", "75 Block"]),
    ]);
    assert_eq!(lines_at(647, Some(5000)), lines_at(647, Some(1300)));
}

/// The maximum of 19019 is 115.00001; a true ceil would show 116.
/// The minimum of 21413 is 32 only in the order of the tables; the order of the row gives 31.
/// `Flags_4` 0x100 of 3851 takes a third of the one-hand damage away.
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_shows_its_tables_and_its_block_curve() {
    check(&[
        (
            2848,
            &["20 - 38 Damage | Speed 2.60", "(11.2 damage per second)"],
        ),
        (
            19019,
            &["44 - 115 Damage | Speed 1.90", "(41.8 damage per second)"],
        ),
        (
            3851,
            &["43 - 66 Damage | Speed 3.50", "(15.6 damage per second)"],
        ),
        (
            21413,
            &["32 - 80 Damage | Speed 2.30", "(24.3 damage per second)"],
        ),
        (18042, &["Adds 17.5 damage per second"]),
        (1201, &["161 Armor", "3 Block"]),
    ]);
}

#[cfg(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath",
    feature = "client-mists"
))]
#[test]
fn the_row_has_resistances_and_a_loss_is_not_shown() {
    let (id, want, loss) = if ACTIVE == ClientProfile::Mists {
        (48718, vec!["+15 Fire Resistance"], Some(10555))
    } else {
        let lines = [
            "+5 Arcane Resistance",
            "+5 Fire Resistance",
            "+5 Nature Resistance",
            "+5 Frost Resistance",
            "+5 Shadow Resistance",
        ];
        (9434, lines.to_vec(), None)
    };
    let lines = |id| {
        let lines = resistance_lines(id);
        lines.into_iter().map(|line| line.left).collect::<Vec<_>>()
    };
    assert_eq!(lines(id), want);
    if let Some(id) = loss {
        assert!(lines(id).is_empty());
    }
}

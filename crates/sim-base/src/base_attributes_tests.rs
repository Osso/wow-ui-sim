use super::{Character, base_attributes};

fn attributes(race_index: usize, class_index: i32, level: i32) -> [f64; 5] {
    base_attributes(Character {
        race_index,
        class_index,
        level,
    })
}

const HUMAN: usize = 0;
const NIGHT_ELF: usize = 3;
const DRUID: i32 = 11;

#[test]
fn a_new_human_warrior_has_the_start_values() {
    assert_eq!(attributes(HUMAN, 1, 1), [23.0, 20.0, 22.0, 20.0, 20.0]);
}

/// Level 59 is not a point of the curve. The values are of a public level table.
#[test]
fn the_curve_gives_the_level_between_two_points() {
    assert_eq!(
        attributes(HUMAN, DRUID, 59),
        [64.0, 59.0, 69.0, 98.0, 108.0]
    );
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_night_elf_druid_of_level_60_has_the_values_that_players_read() {
    let expected = [62.0, 65.0, 69.0, 100.0, 110.0];
    assert_eq!(attributes(NIGHT_ELF, DRUID, 60), expected);
}

#[cfg(feature = "client-wrath")]
#[test]
fn level_80_characters_have_the_values_that_players_read() {
    const DWARF: usize = 2;
    const DRAENEI: usize = 9;
    let night_elf = [170.0, 117.0, 159.0, 36.0, 59.0];
    assert_eq!(attributes(NIGHT_ELF, 1, 80), night_elf);
    let draenei = [75.0, 178.0, 128.0, 90.0, 99.0];
    assert_eq!(attributes(DRAENEI, 3, 80), draenei);
    let dwarf = [180.0, 108.0, 161.0, 34.0, 58.0];
    assert_eq!(attributes(DWARF, 6, 80), dwarf);
}

#[cfg(feature = "client-wrath")]
#[test]
fn a_level_outside_the_curve_has_the_values_of_its_nearest_end() {
    const DEATH_KNIGHT: i32 = 6;
    for (level, end) in [(1, 55), (54, 55), (90, 80)] {
        let [outside, nearest] = [level, end].map(|level| attributes(HUMAN, DEATH_KNIGHT, level));
        assert_eq!(outside, nearest);
    }
}

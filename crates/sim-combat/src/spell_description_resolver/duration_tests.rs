//! `$d` and `$o` with the talents, the auras and the haste of the player (clean room answers 713, B
//! and 718, C).

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
use super::*;

/// `text` for a player with the auras, whose casts are `haste` percent faster.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn shown(auras: &[i32], haste: i32, has_modifiers: bool, text: &str) -> String {
    let mut sim = SimState::default();
    sim.player.buffs = auras.iter().copied().map(tests::aura).collect();
    // Retail and PTR need 46 rating for one percent at level 90.
    sim.player.level = 90;
    sim.player.stats.haste_rating = haste * 46;
    let reader = Reader {
        has_modifiers,
        ..Reader::new(&sim)
    };
    resolve_text(&reader, 1, text)
}

/// Hammer of Justice has 6 seconds and 24188 adds 0.5, Divine Protection (498) has 8: 3 more, and then 100 percent.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn an_aura_of_the_player_changes_a_duration() {
    assert_eq!(shown(&[], 0, true, "$853d"), "6 sec");
    assert_eq!(shown(&[24_188], 0, true, "$853d"), "6.5 sec");
    assert_eq!(shown(&[24_188], 0, true, "${$853d*2}"), "13");
    assert_eq!(shown(&[60_150, 106_226], 0, true, "$498d"), "22 sec");
    // The text of an aura of another unit has no change, except for the spells with the attribute.
    assert_eq!(shown(&[24_188], 0, false, "$853d"), "6 sec");
    assert_eq!(shown(&[340_185], 0, false, "$388007d"), "39 sec");
}

/// Tranquility (740) has 6 seconds and the attribute for haste, and 106224 doubles it. Hammer of Justice has no
/// attribute. An aura of another unit has the haste of the player too.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn haste_shortens_the_duration_of_a_hasted_spell() {
    assert_eq!(shown(&[], 20, true, "$740d, $853d"), "5 sec, 6 sec");
    assert_eq!(shown(&[106_224], 20, true, "$740d"), "10 sec");
    assert_eq!(shown(&[106_224], 20, false, "$740d"), "5 sec");
}

/// Shadow Word: Pain has 18 seconds and 15275 adds 6. Frostbolt has 5, and 11175 adds 33 percent.
#[cfg(feature = "client-wowforever")]
#[test]
fn an_aura_of_the_player_changes_a_duration() {
    assert_eq!(shown(&[], 0, true, "$589d, $116d"), "18 sec, 5 sec");
    assert_eq!(shown(&[15_275], 0, true, "$589d"), "24 sec");
    assert_eq!(shown(&[11_175], 0, true, "${$116d*100}"), "665");
    assert_eq!(shown(&[15_275], 0, false, "$589d"), "18 sec");
}

/// Frenzied Regeneration (22842) heals 8 each second for 3 seconds and once more at the start. 106224 doubles the
/// duration, and 372945 adds one second and a third of the period.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn an_aura_of_the_player_changes_a_total() {
    assert_eq!(shown(&[], 0, true, "$22842o1"), "32");
    assert_eq!(shown(&[106_224], 0, true, "$22842o1"), "56");
    assert_eq!(shown(&[106_224], 0, false, "$22842o1"), "32");
    // 4 seconds by 1.33 and one tick: 4.0075 ticks of 8, 32.06.
    assert_eq!(shown(&[372_945], 0, true, "${$22842o1*100}"), "3206");
}

/// Shadow Word: Pain has 6 ticks of 5, and 15275 adds 2. Rake has 3 ticks of 16, and 1218476 makes the 3 seconds
/// between them 1. That change of the period stays in the text of an aura of another unit.
#[cfg(feature = "client-wowforever")]
#[test]
fn an_aura_of_the_player_changes_a_total() {
    assert_eq!(shown(&[], 0, true, "$589o1, $1822o2"), "30, 48");
    assert_eq!(shown(&[15_275], 0, true, "$589o1"), "40");
    assert_eq!(shown(&[15_275], 0, false, "$589o1"), "30");
    assert_eq!(shown(&[1_218_476], 0, true, "$1822o2"), "144");
    assert_eq!(shown(&[1_218_476], 0, false, "$1822o2"), "144");
}

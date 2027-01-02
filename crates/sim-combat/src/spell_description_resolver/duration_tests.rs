//! `$d` with the talents, the auras and the haste of the player (clean room answer 713, B).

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

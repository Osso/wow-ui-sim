//! The base mana of the player, of which the percentages of the spell costs are.
//! See `docs/specs/spell-recovery.md`.

use crate::lua_api::SimState;

/// Class ID, then the base mana of level 1, 2, 3 and so on. A class without mana has no row.
type ClassRows = &'static [(u8, &'static [i32])];

#[cfg(feature = "client-retail")]
static TABLE: ClassRows = include!("../data/base_mana/retail.rs");
#[cfg(feature = "client-ptr")]
static TABLE: ClassRows = include!("../data/base_mana/ptr.rs");
/// INFERRED for Era, Anniversary and Wrath up to level 60: `data/base_mana/provenance.json` has the
/// evidence.
#[cfg(any(
    feature = "client-wowforever",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath"
))]
static TABLE: ClassRows = include!("../data/base_mana/wowforever.rs");
#[cfg(feature = "client-mists")]
static TABLE: ClassRows = include!("../data/base_mana/mists.rs");
/// Level 61 to 80. INFERRED: the values are of AzerothCore (`THIRD-PARTY-NOTICES.md`).
#[cfg(feature = "client-wrath")]
static LEVELS_61_TO_80: ClassRows = include!("../data/base_mana/wrath_61_80.rs");

/// The supplied value, else the value of the client for the class and the level. `None` only on
/// Wrath above level 80.
pub(crate) fn player_base_mana(sim: &SimState) -> Option<i32> {
    let player = &sim.player;
    player
        .supplied_base_mana
        .or_else(|| client_base_mana(player.class_index, player.level))
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) fn client_base_mana(class_id: i32, level: i32) -> Option<i32> {
    Some(class_base_mana(TABLE, class_id, level))
}

#[cfg(feature = "client-wrath")]
pub(crate) fn client_base_mana(class_id: i32, level: i32) -> Option<i32> {
    match level {
        ..=60 => Some(class_base_mana(TABLE, class_id, level)),
        61..=80 => Some(class_base_mana(LEVELS_61_TO_80, class_id, level - 60)),
        _ => None,
    }
}

/// 0 for a class or a level that the table does not have.
fn class_base_mana(rows: ClassRows, class_id: i32, level: i32) -> i32 {
    let levels = rows.iter().find(|(id, _)| i32::from(*id) == class_id);
    let index = usize::try_from(i64::from(level) - 1).ok();
    levels
        .zip(index)
        .and_then(|((_, levels), index)| levels.get(index).copied())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_class_and_the_level_select_the_value() {
        const ROWS: ClassRows = &[(2, &[40, 55]), (8, &[50, 60])];
        for (class_id, level, want) in [(2, 1, 40), (2, 2, 55), (8, 2, 60), (2, 3, 0), (1, 1, 0)] {
            assert_eq!(class_base_mana(ROWS, class_id, level), want);
        }
        for level in [0, i32::MIN] {
            assert_eq!(class_base_mana(ROWS, 2, level), 0);
        }
    }

    /// A paladin. VERIFIED table rows on Retail, PTR, Forever and Mists.
    #[test]
    fn the_player_has_the_base_mana_of_the_client() {
        let expected: &[(i32, i32)] = if cfg!(feature = "client-mists") {
            &[(60, 880), (90, 60_000)]
        } else if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
            &[(60, 20_000), (90, 250_000)]
        } else if cfg!(feature = "client-wrath") {
            &[(60, 1512), (61, 1656), (70, 2953), (80, 4394)]
        } else {
            &[(20, 412), (60, 1512)]
        };
        let mut sim = SimState::default();
        sim.player.class_index = 2;
        for &(level, base) in expected {
            sim.player.level = level;
            assert_eq!(player_base_mana(&sim), Some(base));
        }
        sim.player.class_index = 1;
        assert_eq!(player_base_mana(&sim), Some(0), "a warrior has no mana");
    }

    #[test]
    fn a_supplied_value_wins() {
        let mut sim = SimState::default();
        sim.player.supplied_base_mana = Some(1234);
        assert_eq!(player_base_mana(&sim), Some(1234));
    }
}

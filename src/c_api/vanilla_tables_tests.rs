//! Era and Anniversary are the same 1.15.9 client. This file runs unchanged under
//! both; the values are rows of build 1.15.9.70003 that Burning Crusade changed.

use super::classic_class_trainer::{self, SPELLS};
use super::classic_professions::{ENCHANTING, catalog as professions};
use super::classic_talents::catalog as talents;
use crate::client_profile::DEFAULT_MAX_PLAYER_LEVEL;
use sim_data_profile::{bag_capacities::BAG_CAPACITIES, item_charges::ITEM_CHARGES};

/// A tier needs five points for each tier above it, and points start at level 10.
fn talent_level(tier: u32) -> i32 {
    10 + (tier as i32 - 1) * 5
}

fn all_talents() -> impl Iterator<Item = &'static talents::Talent> {
    (1..=11)
        .flat_map(talents::class_tabs)
        .flat_map(|tab| &tab.talents)
}

#[test]
fn both_clients_read_the_1_15_9_tables() {
    assert_eq!(all_talents().count(), 432);
    let has_talent = |name| all_talents().any(|talent| talent.name == name);
    assert!(has_talent("Consecration") && !has_talent("Crusader Strike"));

    assert!(classic_class_trainer::spell(639).is_some(), "Holy Light");
    assert!(
        classic_class_trainer::spell(31789).is_none(),
        "Righteous Defense is a Burning Crusade spell"
    );

    let known = |line| professions::recipes(line).filter(|recipe| !recipe.from_trainer);
    assert_eq!((known(164).count(), known(ENCHANTING).count()), (22, 10));

    let bag = |id| BAG_CAPACITIES.iter().find(|row| row.0 == id).copied();
    assert_eq!(bag(1537), Some((1537, 4, 0)));
    assert_eq!(bag(21872), Some((21872, 20, 0)));

    let charges = |id| ITEM_CHARGES.iter().find(|row| row.0 == id).map(|row| row.1);
    assert_eq!((charges(13508), charges(22044)), (Some(3), None));
}

#[test]
fn no_trainer_spell_or_talent_needs_a_level_above_60() {
    assert_eq!(DEFAULT_MAX_PLAYER_LEVEL, 60);
    assert!(!SPELLS.is_empty());
    for spell in SPELLS.iter() {
        assert!(spell.level <= 60, "{} {}", spell.name, spell.rank);
    }
    // The Vanilla trees end at tier 7; Burning Crusade has nine tiers.
    let last_tier = all_talents().map(|talent| talent.tier).max().unwrap();
    assert_eq!((last_tier, talent_level(last_tier)), (7, 40));
}

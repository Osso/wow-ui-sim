//! Garrison followers, their classes and abilities (Retail and PTR).
//!
//! `tools/gen_garrison_followers.py` writes the rows and lists their columns.

use crate::garrison_rows::{Columns, Row, garrison_rows, insert_row, read_rows};
use std::collections::BTreeMap;
use std::sync::LazyLock;

const BOTH_FACTIONS: usize = 2;

pub static CATALOGUE: LazyLock<Catalogue> =
    LazyLock::new(|| Catalogue::parse(include_str!("../data/blizzard/garrison_followers.tsv")));

#[derive(Default)]
pub struct Catalogue {
    pub followers: BTreeMap<u32, Follower>,
    /// The Horde side and the Alliance side of each follower.
    pub sides: BTreeMap<u32, [FollowerSide; 2]>,
    pub follower_types: BTreeMap<u32, FollowerType>,
    pub qualities: Vec<Quality>,
    pub class_specs: BTreeMap<u32, ClassSpec>,
    pub abilities: BTreeMap<u32, Ability>,
    pub categories: BTreeMap<u32, String>,
    pub mechanics: BTreeMap<u32, Mechanic>,
    pub effects: Vec<AbilityEffect>,
    pub set_items: Vec<SetItem>,
    /// The spells that wait for a follower or a mission.
    pub target_spells: BTreeMap<u32, TargetSpell>,
}

garrison_rows! {
    pub struct Follower {
        pub garrison_type: u32,
        pub follower_type: u32,
        pub title: String,
        pub quality: u32,
        pub level: u32,
        pub weapon_item_level: u32,
        pub armor_item_level: u32,
        pub class_id: u32,
        pub flags: u32,
        pub gender: u32,
        pub covenant_id: u32,
        /// The missions that a troop can go on; 0 for other followers.
        pub vitality: u32,
        pub flavor_text: String,
    }

    /// What depends on the faction of the player.
    pub struct FollowerSide {
        pub creature_id: u32,
        pub name: String,
        pub display_id: u32,
        pub race_id: u32,
        pub class_spec_id: u32,
        pub source_text: String,
        pub source_type: i32,
        pub icon: u32,
        pub item_set_id: u32,
        pub texture_kit: String,
        /// Abilities and traits in their order.
        pub abilities: Vec<u32>,
    }

    pub struct FollowerType {
        pub garrison_type: u32,
        pub soft_cap: u32,
        pub building_type_cap: u32,
        pub item_level_cap: u32,
        pub level_bias: u32,
        pub item_level_bias: u32,
        pub flags: u32,
    }

    pub struct Quality {
        pub follower_type: u32,
        pub quality: u32,
        pub class_spec_id: u32,
        pub xp_to_next: u32,
        pub ability_count: u32,
        pub trait_count: u32,
    }

    pub struct ClassSpec {
        pub name: String,
        pub male_name: String,
        pub female_name: String,
        pub atlas: String,
        pub item_set_id: u32,
        pub limit: u32,
        pub flags: u32,
    }

    pub struct Ability {
        pub name: String,
        pub description: String,
        pub category_id: u32,
        pub follower_type: u32,
        pub icon: u32,
        /// The ability that takes its place on the other faction, or 0.
        pub other_faction_id: u32,
        pub flags: u32,
    }

    pub struct Mechanic {
        pub name: String,
        pub description: String,
        pub icon: u32,
        pub category: u32,
    }

    /// An effect that counters a mechanic or changes the chance, time or reward of a mission.
    pub struct AbilityEffect {
        pub ability_id: u32,
        pub action: u32,
        pub target_type: u32,
        /// 0 without a mechanic.
        pub mechanic_id: u32,
        pub base_weight: f64,
        pub max_weight: f64,
        pub value: f64,
        pub record_id: u32,
    }

    pub struct SetItem {
        pub set_id: u32,
        pub slot: u32,
        pub min_item_level: u32,
        pub item_id: u32,
    }

    /// Each list has one value for each effect.
    pub struct TargetSpell {
        /// 1 for a spell that waits for a mission.
        pub on_mission: u32,
        pub effects: Vec<u32>,
        pub values: Vec<u32>,
        pub follower_types: Vec<u32>,
        pub amounts: Vec<u32>,
    }
}

impl Catalogue {
    fn parse(rows: &str) -> Self {
        let mut catalogue = Self::default();
        read_rows(rows, |tag, row| catalogue.add(tag, row));
        catalogue
    }

    fn add(&mut self, tag: &str, row: Columns) {
        match tag {
            "F" => insert_row(&mut self.followers, row),
            "S" => self.add_side(row),
            "T" => insert_row(&mut self.follower_types, row),
            "Q" => self.qualities.push(Quality::read(row)),
            "C" => insert_row(&mut self.class_specs, row),
            "A" => insert_row(&mut self.abilities, row),
            "G" => insert_row(&mut self.categories, row),
            "M" => insert_row(&mut self.mechanics, row),
            "E" => self.effects.push(AbilityEffect::read(row)),
            "I" => self.set_items.push(SetItem::read(row)),
            "P" => insert_row(&mut self.target_spells, row),
            _ => panic!("unknown garrison row {tag:?}"),
        }
    }

    /// The Horde row of a follower comes before its Alliance row.
    fn add_side(&mut self, mut row: Columns) {
        let follower = row.read();
        let faction: usize = row.read();
        let side = FollowerSide::read(row);
        let sides = self
            .sides
            .entry(follower)
            .or_insert_with(|| [side.clone(), side.clone()]);
        if faction != BOTH_FACTIONS {
            sides[faction] = side;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Follower 159 is a Shaman of the Horde and a Hunter of the Alliance.
    #[test]
    fn a_follower_has_the_class_and_abilities_of_the_faction() {
        let sides = &CATALOGUE.sides[&159];
        let class = |side: &FollowerSide| CATALOGUE.class_specs[&side.class_spec_id].name.clone();
        let first = |side: &FollowerSide| CATALOGUE.abilities[&side.abilities[0]].name.clone();
        assert_eq!(
            sides.each_ref().map(class),
            ["Elemental Shaman", "Marksmanship Hunter"]
        );
        assert_eq!(sides.each_ref().map(first), ["Hex", "Counter Shot"]);
    }

    #[test]
    fn a_follower_without_a_faction_difference_has_both_sides() {
        let sides = &CATALOGUE.sides[&6];
        assert_eq!(sides[0].name, "Troll Female");
        assert_eq!(sides[0].creature_id, sides[1].creature_id);
    }

    #[test]
    fn every_link_of_the_catalogue_has_its_row() {
        for side in CATALOGUE.sides.values().flatten() {
            assert!(
                side.abilities
                    .iter()
                    .all(|id| CATALOGUE.abilities.contains_key(id))
            );
        }
        for effect in &CATALOGUE.effects {
            let mechanic = effect.mechanic_id;
            assert!(mechanic == 0 || CATALOGUE.mechanics.contains_key(&mechanic));
        }
    }
}

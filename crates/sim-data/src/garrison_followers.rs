//! Garrison followers, their classes and abilities (Retail and PTR).
//!
//! `tools/gen_garrison_followers.py` writes the rows and lists their columns.

use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::LazyLock;

const ROWS: &str = include_str!("../data/garrison_followers.tsv");
const BOTH_FACTIONS: usize = 2;

pub static CATALOGUE: LazyLock<Catalogue> = LazyLock::new(|| Catalogue::parse(ROWS));

#[derive(Default)]
pub struct Catalogue {
    pub followers: BTreeMap<u32, Follower>,
    pub follower_types: BTreeMap<u32, FollowerType>,
    pub qualities: Vec<Quality>,
    pub class_specs: BTreeMap<u32, ClassSpec>,
    pub abilities: BTreeMap<u32, Ability>,
    pub categories: BTreeMap<u32, String>,
    pub mechanics: BTreeMap<u32, Mechanic>,
    pub effects: Vec<MechanicEffect>,
    pub set_items: Vec<SetItem>,
}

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
    /// Horde, Alliance.
    pub sides: [FollowerSide; 2],
}

/// What depends on the faction of the player.
#[derive(Clone, Debug, Default, PartialEq)]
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

/// An ability effect that names a mechanic.
pub struct MechanicEffect {
    pub ability_id: u32,
    pub action: u32,
    pub target_type: u32,
    pub mechanic_id: u32,
}

pub struct SetItem {
    pub set_id: u32,
    pub slot: u32,
    pub min_item_level: u32,
    pub item_id: u32,
}

/// The columns of one row, read from left to right. The generator writes each column.
struct Columns<'a>(std::str::Split<'a, char>);

impl Columns<'_> {
    fn raw(&mut self) -> &str {
        self.0.next().expect("garrison row has all columns")
    }

    fn number<T: FromStr>(&mut self) -> T {
        let text = self.raw();
        text.parse()
            .unwrap_or_else(|_| panic!("garrison row has a number, not {text:?}"))
    }

    fn text(&mut self) -> String {
        self.raw().replace("\\n", "\n")
    }
}

impl Catalogue {
    fn parse(rows: &str) -> Self {
        let mut catalogue = Self::default();
        for row in rows.lines().filter(|row| !row.starts_with('#')) {
            let mut columns = Columns(row.split('\t'));
            let tag = columns.raw().to_owned();
            catalogue.add(&tag, columns);
        }
        catalogue
    }

    fn add(&mut self, tag: &str, mut row: Columns) {
        match tag {
            "F" => drop(self.followers.insert(row.number(), follower(row))),
            "S" => self.add_side(row),
            "T" => drop(self.follower_types.insert(row.number(), follower_type(row))),
            "Q" => self.qualities.push(quality(row)),
            "C" => drop(self.class_specs.insert(row.number(), class_spec(row))),
            "A" => drop(self.abilities.insert(row.number(), ability(row))),
            "G" => drop(self.categories.insert(row.number(), row.text())),
            "M" => drop(self.mechanics.insert(row.number(), mechanic(row))),
            "E" => self.effects.push(mechanic_effect(row)),
            "X" => self.add_abilities(row),
            "I" => self.set_items.push(set_item(row)),
            _ => panic!("unknown garrison row {tag:?}"),
        }
    }

    fn follower_mut(&mut self, id: u32) -> &mut Follower {
        self.followers
            .get_mut(&id)
            .expect("the follower row comes before its other rows")
    }

    fn add_side(&mut self, mut row: Columns) {
        let follower = self.follower_mut(row.number());
        let faction: usize = row.number();
        let side = follower_side(row);
        if faction == BOTH_FACTIONS {
            follower.sides = [side.clone(), side];
        } else {
            follower.sides[faction] = side;
        }
    }

    fn add_abilities(&mut self, mut row: Columns) {
        let follower = self.follower_mut(row.number());
        let faction: usize = row.number();
        follower.sides[faction].abilities = row
            .raw()
            .split(',')
            .map(|id| id.parse().expect("ability ID"))
            .collect();
    }
}

fn follower(mut row: Columns) -> Follower {
    Follower {
        garrison_type: row.number(),
        follower_type: row.number(),
        title: row.text(),
        quality: row.number(),
        level: row.number(),
        weapon_item_level: row.number(),
        armor_item_level: row.number(),
        class_id: row.number(),
        flags: row.number(),
        gender: row.number(),
        covenant_id: row.number(),
        sides: Default::default(),
    }
}

fn follower_side(mut row: Columns) -> FollowerSide {
    FollowerSide {
        creature_id: row.number(),
        name: row.text(),
        display_id: row.number(),
        race_id: row.number(),
        class_spec_id: row.number(),
        source_text: row.text(),
        source_type: row.number(),
        icon: row.number(),
        item_set_id: row.number(),
        texture_kit: row.text(),
        abilities: Vec::new(),
    }
}

fn follower_type(mut row: Columns) -> FollowerType {
    FollowerType {
        garrison_type: row.number(),
        soft_cap: row.number(),
        building_type_cap: row.number(),
        item_level_cap: row.number(),
        level_bias: row.number(),
        item_level_bias: row.number(),
        flags: row.number(),
    }
}

fn quality(mut row: Columns) -> Quality {
    Quality {
        follower_type: row.number(),
        quality: row.number(),
        class_spec_id: row.number(),
        xp_to_next: row.number(),
        ability_count: row.number(),
        trait_count: row.number(),
    }
}

fn class_spec(mut row: Columns) -> ClassSpec {
    ClassSpec {
        name: row.text(),
        male_name: row.text(),
        female_name: row.text(),
        atlas: row.text(),
        item_set_id: row.number(),
        limit: row.number(),
        flags: row.number(),
    }
}

fn ability(mut row: Columns) -> Ability {
    Ability {
        name: row.text(),
        description: row.text(),
        category_id: row.number(),
        follower_type: row.number(),
        icon: row.number(),
        other_faction_id: row.number(),
        flags: row.number(),
    }
}

fn mechanic(mut row: Columns) -> Mechanic {
    Mechanic {
        name: row.text(),
        description: row.text(),
        icon: row.number(),
        category: row.number(),
    }
}

fn mechanic_effect(mut row: Columns) -> MechanicEffect {
    MechanicEffect {
        ability_id: row.number(),
        action: row.number(),
        target_type: row.number(),
        mechanic_id: row.number(),
    }
}

fn set_item(mut row: Columns) -> SetItem {
    SetItem {
        set_id: row.number(),
        slot: row.number(),
        min_item_level: row.number(),
        item_id: row.number(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Follower 159 is a Shaman of the Horde and a Hunter of the Alliance.
    #[test]
    fn a_follower_has_the_class_and_abilities_of_the_faction() {
        let sides = &CATALOGUE.followers[&159].sides;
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
        let follower = &CATALOGUE.followers[&6];
        assert_eq!(follower.sides[0].name, "Troll Female");
        assert_eq!(follower.sides[0].creature_id, follower.sides[1].creature_id);
    }

    #[test]
    fn every_link_of_the_catalogue_has_its_row() {
        for side in CATALOGUE.followers.values().flat_map(|row| &row.sides) {
            assert!(
                side.abilities
                    .iter()
                    .all(|id| CATALOGUE.abilities.contains_key(id))
            );
        }
        for effect in &CATALOGUE.effects {
            assert!(CATALOGUE.mechanics.contains_key(&effect.mechanic_id));
        }
    }
}

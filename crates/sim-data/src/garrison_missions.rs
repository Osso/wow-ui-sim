//! Garrison missions, their encounters and mechanics (Retail and PTR).
//!
//! `tools/gen_garrison_missions.py` writes the rows and lists their columns.

use crate::garrison_rows::{Columns, Row, garrison_rows, insert_row, read_rows};
use std::collections::BTreeMap;
use std::sync::LazyLock;

pub static CATALOGUE: LazyLock<Catalogue> =
    LazyLock::new(|| Catalogue::parse(include_str!("../data/blizzard/garrison_missions.tsv")));

#[derive(Default)]
pub struct Catalogue {
    pub missions: BTreeMap<u32, Mission>,
    pub mission_types: BTreeMap<u32, MissionType>,
    pub mission_encounters: Vec<MissionEncounter>,
    pub encounter_sets: BTreeMap<u32, IdList>,
    pub encounters: BTreeMap<u32, Encounter>,
    pub mechanics: BTreeMap<u32, Mechanic>,
    pub mechanic_sets: BTreeMap<u32, IdList>,
    pub offer_positions: BTreeMap<u32, OfferPosition>,
    pub mission_followers: Vec<MissionFollower>,
}

garrison_rows! {
    pub struct Mission {
        pub name: String,
        pub location: String,
        pub description: String,
        pub map_x: f64,
        pub map_y: f64,
        pub world_x: f64,
        pub world_y: f64,
        pub garrison_type: u32,
        pub mission_type: u32,
        pub follower_type: u32,
        pub max_followers: u32,
        pub cost: u32,
        pub cost_currency: u32,
        pub offer_position_id: u32,
        pub texture_kit: String,
        pub environment_mechanic: u32,
        pub environment_mechanic_type: u32,
        pub player_condition_id: u32,
        pub mission_set_id: u32,
        /// -1 in 16 rows.
        pub level: i32,
        pub item_level: u32,
        pub duration_seconds: u32,
        pub offer_seconds: u32,
        pub base_chance: u32,
        pub base_xp: u32,
        pub overmax_reward_pack_id: u32,
        pub follower_death_chance: u32,
        pub area_id: u32,
        pub flags: u32,
        pub auto_scalar: f64,
        pub auto_scalar_curve_id: u32,
        pub environment_caster_id: u32,
    }

    pub struct MissionType {
        pub name: String,
        pub atlas: String,
    }

    /// One encounter of a mission: a given one, or one of a set. The other ID is 0.
    pub struct MissionEncounter {
        pub mission_id: u32,
        pub order: u32,
        /// -1 for a mission without a board.
        pub board_index: i32,
        pub encounter_id: u32,
        pub encounter_set_id: u32,
    }

    /// The members of a set.
    pub struct IdList {
        pub ids: Vec<u32>,
    }

    pub struct Encounter {
        pub name: String,
        pub creature_id: u32,
        pub portrait: u32,
        pub texture_kit: String,
        pub scale: f64,
        pub height: f64,
        pub flags: u32,
        pub auto_combatant_id: u32,
        pub mechanics: Vec<u32>,
        pub mechanic_sets: Vec<u32>,
    }

    pub struct Mechanic {
        pub mechanic_type: u32,
        pub factor: f64,
        pub ability_id: u32,
    }

    pub struct OfferPosition {
        pub x: f64,
        pub y: f64,
        pub texture_kit: String,
    }

    /// A follower, or a follower set, that a mission names.
    pub struct MissionFollower {
        pub mission_id: u32,
        pub follower_id: u32,
        pub follower_set_id: u32,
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
            "M" => insert_row(&mut self.missions, row),
            "Y" => insert_row(&mut self.mission_types, row),
            "L" => self.mission_encounters.push(MissionEncounter::read(row)),
            "S" => insert_row(&mut self.encounter_sets, row),
            "N" => insert_row(&mut self.encounters, row),
            "H" => insert_row(&mut self.mechanics, row),
            "Z" => insert_row(&mut self.mechanic_sets, row),
            "P" => insert_row(&mut self.offer_positions, row),
            "F" => self.mission_followers.push(MissionFollower::read(row)),
            _ => panic!("unknown garrison row {tag:?}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mission_has_its_text_cost_and_length() {
        let mission = &CATALOGUE.missions[&1173];
        assert_eq!(mission.name, "A Gooey Job");
        assert_eq!((mission.cost, mission.cost_currency), (150, 1220));
        assert_eq!(mission.duration_seconds, 28_800);
    }

    #[test]
    fn a_mission_encounter_is_one_encounter_or_a_set() {
        for link in &CATALOGUE.mission_encounters {
            assert!(CATALOGUE.missions.contains_key(&link.mission_id));
            let known = (
                CATALOGUE.encounters.contains_key(&link.encounter_id),
                CATALOGUE
                    .encounter_sets
                    .contains_key(&link.encounter_set_id),
            );
            assert!(known.0 != known.1, "mission {}", link.mission_id);
        }
    }
}

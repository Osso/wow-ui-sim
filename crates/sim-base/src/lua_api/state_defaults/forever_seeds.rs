//! Seeded mounts, companions and titles of WoW Forever.
//!
//! Only IDs of the 70707 tables and the scenario values are written here. The types and the icons
//! come from the table rows, the names from the spell table, the companion names and CharTitles.

use super::{MountData, PetData, PetSeed, forever_companion_name, pet_from_seed};
use crate::spell_lookup::{get_spell_icon, get_spell_name};

const MOUNT_ROWS: &str =
    include_str!("../../../../../data/blizzard/db2/wowforever-1.60.1.71619/MountRows.tsv");
const PET_ROWS: &str = include_str!(
    "../../../../../data/blizzard/db2/wowforever-1.60.1.71619/BattlePetSpeciesRows.tsv"
);
const TITLE_ROWS: &str =
    include_str!("../../../../../data/blizzard/db2/wowforever-1.60.1.71619/CharTitlesRows.tsv");

/// Mount IDs in the order of the journal.
const MOUNTS: [u32; 10] = [6, 91, 107, 9, 11, 18, 21, 71, 125, 69];
const UNCOLLECTED_MOUNT: u32 = 69;

/// Each seeded mount has MountType.Type 0, a ground mount: type filter 1.
const GROUND_FILTER: i32 = 1;

/// (species, level, quality, collected)
const PETS: [(u32, i32, i32, bool); 10] = [
    (39, 25, 3, true),
    (87, 25, 3, true),
    (68, 1, 1, true),
    (162, 25, 4, true),
    (341, 25, 4, true),
    (56, 25, 3, true),
    (72, 25, 3, true),
    (40, 1, 1, true),
    (47, 25, 3, true),
    (757, 25, 4, false),
];

/// Known titles: Private, Corporal, Master Angler.
const KNOWN_TITLES: [i32; 3] = [8, 9, 37];

/// The columns after the ID of the row with this ID.
fn columns<const N: usize>(rows: &'static str, id: i32) -> [&'static str; N] {
    let id = id.to_string();
    let row = rows.lines().skip(2).find_map(|row| {
        let (key, values) = row.split_once('\t')?;
        (key == id).then_some(values)
    });
    let row = row.expect("seeded ID has a row in the table of the client");
    let values: Vec<_> = row.split('\t').collect();
    values.try_into().expect("columns of the table")
}

fn number(value: &str) -> i32 {
    value.parse().expect("table number")
}

pub(super) fn mounts() -> Vec<MountData> {
    MOUNTS.into_iter().map(mount).collect()
}

fn mount(mount_id: u32) -> MountData {
    let [spell_id, mount_type, source_type] = columns(MOUNT_ROWS, mount_id as i32).map(number);
    let spell_id = spell_id as u32;
    let is_collected = mount_id != UNCOLLECTED_MOUNT;
    MountData {
        mount_id,
        name: get_spell_name(spell_id)
            .expect("mount spell has a name")
            .to_owned(),
        spell_id,
        icon: get_spell_icon(spell_id).expect("mount spell has an icon"),
        is_collected,
        is_usable: is_collected,
        mount_type: mount_type as u32,
        filter_type: GROUND_FILTER,
        source_type,
        // The table has no source text and no description.
        source_text: String::new(),
        lore_text: String::new(),
        link_selection: None,
        faction: super::seed_mount_faction(mount_id),
        player_condition: None,
    }
}

pub(super) fn pets() -> Vec<PetData> {
    let seed = |(species, level, quality, collected)| -> PetSeed {
        let [icon, pet_type] = columns(PET_ROWS, species as i32).map(number);
        let name = forever_companion_name(species).expect("species has a companion name");
        (
            species,
            name,
            icon as u32,
            pet_type,
            level,
            quality,
            collected,
        )
    };
    let seeds = PETS.into_iter().map(seed);
    seeds.enumerate().map(pet_from_seed).collect()
}

/// (title mask, name format) of the known titles.
pub(in crate::lua_api) fn titles() -> impl Iterator<Item = (i32, &'static str)> {
    KNOWN_TITLES.into_iter().map(|mask| {
        let [format] = columns(TITLE_ROWS, mask);
        (mask, format)
    })
}

#[cfg(all(test, feature = "client-wowforever"))]
mod tests {
    use super::*;

    #[test]
    fn the_seeded_mounts_are_rows_of_the_client() {
        let rows = mounts();
        let names: Vec<_> = rows.iter().map(|mount| mount.name.as_str()).collect();
        let expected = [
            "Brown Horse",
            "Swift Palomino",
            "Swift Stormsaber",
            "Black Stallion",
            "Pinto Horse",
            "Chestnut Mare",
            "Gray Ram",
            "Gray Kodo",
            "Riding Turtle",
            "Rivendare's Deathcharger",
        ];
        assert_eq!(names, expected);
        let horse = &rows[0];
        assert_eq!(
            (
                horse.spell_id,
                horse.icon,
                horse.mount_type,
                horse.source_type
            ),
            (458, 132261, 469, -1)
        );
        let uncollected = rows.iter().filter(|mount| !mount.is_collected);
        assert_eq!(uncollected.count(), 1);
    }

    #[test]
    fn the_seeded_companions_are_rows_of_the_client() {
        let rows: Vec<_> = pets()
            .into_iter()
            .map(|pet| (pet.species_id, pet.name, pet.icon, pet.pet_type))
            .collect();
        assert_eq!(rows.len(), 10);
        let squashling = (162, "Sinister Squashling".to_owned(), 134015, 6);
        assert_eq!(rows[3], squashling);
        assert_eq!(rows[4], (341, "Lunar Lantern".to_owned(), 236704, 5));
        assert_eq!(rows[9], (757, "Tiny Green Dragon".to_owned(), 134333, 4));
    }

    #[test]
    fn the_known_titles_are_rows_of_the_client() {
        let expected = [
            (8, "Private %s"),
            (9, "Corporal %s"),
            (37, "Master Angler %s"),
        ];
        assert_eq!(titles().collect::<Vec<_>>(), expected);
    }
}

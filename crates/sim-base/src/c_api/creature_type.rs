//! The `CreatureType` rows. VERIFIED: the tables of Retail, PTR, Forever, Mists, Wrath and Era have
//! the same name for each ID that they have. INFERRED: Anniversary has the rows of Era.

use crate::client_profile::{ACTIVE, ClientProfile};

pub struct CreatureType {
    pub id: u32,
    pub name: &'static str,
}

const NAMES: [&str; 15] = [
    "Beast",
    "Dragonkin",
    "Demon",
    "Elemental",
    "Giant",
    "Undead",
    "Humanoid",
    "Critter",
    "Mechanical",
    "Not specified",
    "Totem",
    "Non-combat Pet",
    "Gas Cloud",
    "Wild Pet",
    "Aberration",
];

fn has_row(id: u32) -> bool {
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::Mists => true,
        ClientProfile::WowForever => !matches!(id, 13 | 15),
        ClientProfile::Wrath => id <= 13,
        ClientProfile::Era | ClientProfile::Anniversary => id <= 11,
    }
}

/// The rows of the client, by ID.
pub fn all() -> impl Iterator<Item = CreatureType> {
    (1..)
        .zip(NAMES)
        .map(|(id, name)| CreatureType { id, name })
        .filter(|row| has_row(row.id))
}

pub fn by_id(id: u32) -> Option<CreatureType> {
    all().find(|row| row.id == id)
}

pub fn by_name(name: &str) -> Option<CreatureType> {
    all().find(|row| row.name == name)
}

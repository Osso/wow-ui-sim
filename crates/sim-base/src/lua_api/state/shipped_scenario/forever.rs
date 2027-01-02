//! Reputation and bank of the level 20 example character on Forever.
//!
//! Names, descriptions, headers and base standings: `Faction.csv` of 1.60.1.70707. Which factions
//! the list has, and a standing above its base, is a scenario choice.

use super::SimState;
use crate::c_api::reputation_model::ReputationFaction;

/// Standing number with the range of its bar.
const NEUTRAL: (i32, i32, i32) = (4, 0, 3_000);
const FRIENDLY: (i32, i32, i32) = (5, 3_000, 9_000);

fn header(faction_id: i32, name: &str) -> ReputationFaction {
    ReputationFaction {
        faction_id,
        name: Some(name.into()),
        is_header: true,
        ..Default::default()
    }
}

fn member(
    (faction_id, name, description): (i32, &str, &str),
    (reaction, bottom, top): (i32, i32, i32),
    standing: i32,
) -> ReputationFaction {
    ReputationFaction {
        faction_id,
        name: Some(name.into()),
        description: Some(description.into()),
        reaction,
        bottom,
        top,
        standing,
        can_set_inactive: true,
        ..Default::default()
    }
}

const STORMWIND: (i32, &str, &str) = (
    72,
    "Stormwind",
    "One of the last bastions of human power, this Alliance capital is ruled by the child king, \
     Anduin Wrynn.",
);
const IRONFORGE: (i32, &str, &str) = (
    47,
    "Ironforge",
    "This Alliance capital is the pride of the Dun Morogh dwarves.  Home to King Magni.",
);
const GNOMEREGAN: (i32, &str, &str) = (
    54,
    "Gnomeregan Exiles",
    "The former denizens of Gnomeregan, now living in exile in Ironforge and in league with the \
     Alliance.",
);
const DARNASSUS: (i32, &str, &str) = (
    69,
    "Darnassus",
    "The Alliance capital is populated by Night Elves and is located in the island of Teldrassil.  \
     Ruled by the Priestess of the Moon, Tyrande Whisperwind.",
);
const BOOTY_BAY: (i32, &str, &str) = (
    21,
    "Booty Bay",
    "This booming coastal city is run by Baron Revilgaz of the Blackwater Raiders.  Mortal enemies \
     of the Bloodsail Buccaneers and part of the Steamwheedle Cartel.",
);

impl SimState {
    pub(super) fn seed_forever_reputation(&mut self) {
        self.reputation.factions = vec![
            header(469, "Alliance"),
            member(DARNASSUS, FRIENDLY, 3_100),
            member(GNOMEREGAN, FRIENDLY, 3_100),
            member(IRONFORGE, FRIENDLY, 3_100),
            member(STORMWIND, FRIENDLY, 5_450),
            header(169, "Steamwheedle Cartel"),
            member(BOOTY_BAY, NEUTRAL, 500),
        ];
    }

    pub(super) fn seed_forever_bank(&mut self) {
        self.seed_bank_tabs(&[(6, "Crafting", 133216), (7, "Equipment", 134583)]);
        self.insert_scenario_items(&[(6, 1, 2840, 36), (6, 2, 2589, 20), (7, 1, 2852, 1)]);
    }
}

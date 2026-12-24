//! Default reputation list of the shipped Mists scenario.
//!
//! VERIFIED from client build 5.5.4.70268: IDs, headers, names, descriptions, expansions and
//! reputation indices. Which factions the list has and every standing are samples of the
//! simulator, not native evidence.

use super::*;
use crate::c_api::mists_faction_catalog::{FactionRecord, record, records};
use crate::c_api::reputation_model::ReputationFaction;
use crate::lua_api::game_data::RACE_DATA;

const MISTS_OF_PANDARIA: i32 = 1245;
const CATACLYSM: i32 = 1162;
const ALLIANCE: i32 = 469;
const HORDE: i32 = 67;
/// The sample faction on the reputation bar: Golden Lotus.
const WATCHED: i32 = 1269;

/// Standing ID and bar range.
type Standing = (i32, i32, i32);
const NEUTRAL: Standing = (4, 0, 3_000);
const FRIENDLY: Standing = (5, 3_000, 9_000);
const HONORED: Standing = (6, 9_000, 21_000);
const REVERED: Standing = (7, 21_000, 42_000);
const EXALTED: Standing = (8, 42_000, 42_999);

const SAMPLE_STANDINGS: &[(i32, Standing, i32)] = &[
    (WATCHED, REVERED, 28_400),
    (1270, HONORED, 14_250),
    (1271, FRIENDLY, 5_600),
    (1337, FRIENDLY, 3_900),
    (1341, HONORED, 11_000),
    (1345, NEUTRAL, 1_500),
    (1135, HONORED, 10_000),
    (1158, REVERED, 22_000),
    (1171, EXALTED, 42_500),
    (1173, HONORED, 12_500),
];
const CITY_STANDING: (Standing, i32) = (FRIENDLY, 4_000);

fn sample_row(record: &FactionRecord) -> ReputationFaction {
    let ((reaction, bottom, top), standing) = SAMPLE_STANDINGS
        .iter()
        .find(|(id, ..)| *id == record.id)
        .map_or(CITY_STANDING, |&(_, band, standing)| (band, standing));
    ReputationFaction {
        reaction,
        bottom,
        top,
        standing,
        ..record.neutral_row()
    }
}

/// The header, then its factions.
fn group(header: i32) -> impl Iterator<Item = ReputationFaction> {
    let members = records()
        .filter(move |record| record.parent == header)
        .map(|record| sample_row(&record));
    record(header)
        .map(|record| record.header_row())
        .into_iter()
        .chain(members)
}

impl SimState {
    pub(super) fn seed_mists_reputation(&mut self) {
        let is_horde = RACE_DATA[self.player.race_index].2 == "Horde";
        let side = if is_horde { HORDE } else { ALLIANCE };
        self.reputation.factions = [MISTS_OF_PANDARIA, CATACLYSM, side]
            .into_iter()
            .flat_map(group)
            .collect();
        self.last_watched_reputation_slot_request =
            record(WATCHED).map(|record| record.reputation_index as i16);
    }
}

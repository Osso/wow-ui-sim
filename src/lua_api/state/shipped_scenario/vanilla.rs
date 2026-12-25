//! Default reputation list of the Vanilla clients (Era and Anniversary).
//!
//! VERIFIED from client build 1.15.9.70576 (data/factions/era.tsv): faction IDs,
//! headers, names, descriptions and base reputations. Which factions the list has
//! is a simulator choice. Each standing is the base reputation of the record for
//! the race and class of the player, also a simulator choice, not native evidence.

use super::*;
use crate::global_strings::get_global_string;
use crate::lua_api::game_data::RACE_DATA;

const CATALOG: &str = include_str!("../../../../data/factions/era.tsv");

const ALLIANCE: u32 = 469;
const HORDE: u32 = 67;
const STEAMWHEEDLE_CARTEL: u32 = 169;

const FLAG_AT_WAR: i64 = 2;
const FLAG_PEACE_FORCED: i64 = 16;
/// INFERRED: war cannot be declared off below Unfriendly.
const PEACE_MINIMUM: i64 = -3000;
/// INFERRED: bar range of each standing, from Hated to Exalted.
const STANDINGS: [(i64, i64); 8] = [
    (-42000, -6000),
    (-6000, -3000),
    (-3000, 0),
    (0, 3000),
    (3000, 9000),
    (9000, 21000),
    (21000, 42000),
    (42000, 42999),
];

struct Record {
    id: u32,
    parent: u32,
    name: &'static str,
    description: &'static str,
    /// `race mask:class mask:base:flags`.
    base_reputations: [&'static str; 4],
}

/// Race and class bits of the player. `RACE_DATA` 0..8 are the race IDs 1..=8.
#[derive(Clone, Copy)]
struct Character {
    race: i64,
    class: i64,
}

fn parse_record(line: &'static str) -> Record {
    let mut fields = line.split('\t');
    let mut next = || fields.next().expect("faction catalog column");
    let number = |field: &str| field.parse().expect("faction catalog number");
    Record {
        id: number(next()),
        parent: number(next()),
        name: next(),
        description: next(),
        base_reputations: [next(), next(), next(), next()],
    }
}

/// Base reputation and flags of the slot, if it applies to the character.
fn slot_for(slot: &str, character: Character) -> Option<(i64, i64)> {
    let mut numbers = slot
        .split(':')
        .map(|field| field.parse::<i64>().expect("faction catalog number"));
    let mut next = || numbers.next().expect("faction catalog base reputation");
    let (races, classes, base, flags) = (next(), next(), next(), next());
    let applies = races & character.race != 0 && (classes == 0 || classes & character.class != 0);
    applies.then_some((base, flags))
}

/// Standing ID and bar range of a reputation value.
fn standing_of(earned: i64) -> (i32, i64, i64) {
    let index = STANDINGS
        .iter()
        .rposition(|&(bottom, _)| earned >= bottom)
        .unwrap_or(0);
    let (bottom, top) = STANDINGS[index];
    (index as i32 + 1, bottom, top)
}

fn faction_entry(record: &Record, is_header: bool, character: Character) -> FactionEntry {
    let (earned, flags) = record
        .base_reputations
        .iter()
        .find_map(|slot| slot_for(slot, character))
        .unwrap_or((0, 0));
    let (standing, bottom, top) = standing_of(earned);
    let may_toggle = flags & FLAG_PEACE_FORCED == 0 && earned >= PEACE_MINIMUM;
    FactionEntry {
        faction_id: record.id,
        name: record.name.into(),
        description: record.description.into(),
        standing,
        bottom,
        top,
        earned,
        at_war: flags & FLAG_AT_WAR != 0,
        can_toggle_at_war: !is_header && may_toggle,
        is_header,
        has_rep: !is_header,
        ..FactionEntry::default()
    }
}

/// The factions of one header, by name.
fn members(records: &[Record], parent: u32, character: Character) -> Vec<FactionEntry> {
    let mut rows: Vec<_> = records
        .iter()
        .filter(|record| record.parent == parent)
        .filter(|record| ![ALLIANCE, HORDE, STEAMWHEEDLE_CARTEL].contains(&record.id))
        .map(|record| faction_entry(record, false, character))
        .collect();
    rows.sort_by(|left, right| left.name.cmp(&right.name));
    rows
}

fn group(records: &[Record], header: u32, character: Character) -> Vec<FactionEntry> {
    let record = records
        .iter()
        .find(|record| record.id == header)
        .expect("faction catalog header");
    let mut rows = vec![faction_entry(record, true, character)];
    rows.extend(members(records, header, character));
    rows
}

/// The factions without a header go under "Other", which has no faction record.
fn other_group(records: &[Record], character: Character) -> Vec<FactionEntry> {
    let header = FactionEntry {
        name: get_global_string("FACTION_OTHER")
            .expect("classic global string")
            .into(),
        is_header: true,
        ..FactionEntry::default()
    };
    let mut rows = vec![header];
    rows.extend(members(records, 0, character));
    rows
}

fn vanilla_factions(side: u32, character: Character) -> Vec<FactionEntry> {
    let records: Vec<_> = CATALOG
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(parse_record)
        .collect();
    let mut factions = group(&records, side, character);
    factions.extend(group(&records, STEAMWHEEDLE_CARTEL, character));
    factions.extend(other_group(&records, character));
    factions
}

impl SimState {
    pub(super) fn seed_vanilla_reputation(&mut self) {
        let character = Character {
            race: 1 << self.player.race_index,
            class: 1 << (self.player.class_index - 1),
        };
        let faction = RACE_DATA.get(self.player.race_index).map(|race| race.2);
        let side = if faction == Some("Horde") {
            HORDE
        } else {
            ALLIANCE
        };
        self.factions = vanilla_factions(side, character);
    }
}

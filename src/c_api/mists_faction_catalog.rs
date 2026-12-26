//! Faction records of the Mists client.
//!
//! VERIFIED from client build 5.5.4.70268 (data/factions/mists*.tsv): every value here except
//! the neutral standing. Which records `mists.tsv` has is a simulator choice.

use crate::c_api::reputation_model::ReputationFaction;

const CATALOG: &str = include_str!("../../data/factions/mists.tsv");
/// `Flags` of every faction of the client.
const FLAGS: &str = include_str!("../../data/factions/mists-flags.tsv");

/// VERIFIED (clean room answer 174): either bit makes the reputation account-wide.
const ACCOUNT_WIDE_FLAGS: u32 = 0x14;
/// Bit of `ReputationFlags_0`. INFERRED meaning, as on the Vanilla clients.
const FLAG_PEACE_FORCED: u32 = 16;

pub(crate) struct FactionRecord {
    pub id: i32,
    /// The header of the faction.
    pub parent: i32,
    expansion: i32,
    pub reputation_index: i32,
    reputation_flags: u32,
    name: &'static str,
    description: &'static str,
}

fn data_lines(table: &'static str) -> impl Iterator<Item = &'static str> {
    table.lines().filter(|line| !line.starts_with('#'))
}

fn parse_record(line: &'static str) -> FactionRecord {
    let mut fields = line.split('\t');
    let mut next = || fields.next().expect("faction catalog column");
    let number = |field: &str| field.parse().expect("faction catalog number");
    FactionRecord {
        id: number(next()),
        parent: number(next()),
        expansion: number(next()),
        reputation_index: number(next()),
        reputation_flags: next().parse().expect("faction catalog flags"),
        description: next(),
        name: next(),
    }
}

pub(crate) fn records() -> impl Iterator<Item = FactionRecord> {
    data_lines(CATALOG).map(parse_record)
}

pub(crate) fn record(id: i32) -> Option<FactionRecord> {
    records().find(|record| record.id == id)
}

/// VERIFIED (clean room answer 174): a missing record is not account-wide.
pub(crate) fn is_account_wide(id: i32) -> bool {
    let flags = data_lines(FLAGS)
        .map(|line| line.split_once('\t').expect("faction flags column"))
        .find(|(faction_id, _)| faction_id.parse() == Ok(id))
        .map(|(_, flags)| flags.parse::<u32>().expect("faction flags number"));
    flags.is_some_and(|flags| flags & ACCOUNT_WIDE_FLAGS != 0)
}

impl FactionRecord {
    /// A faction with the standing of a base reputation of 0. INFERRED: 0 of 3000, neutral.
    pub(crate) fn neutral_row(&self) -> ReputationFaction {
        ReputationFaction {
            faction_id: self.id,
            name: Some(self.name.to_owned()),
            description: Some(self.description.to_owned()),
            reaction: 4,
            top: 3000,
            can_toggle_at_war: self.reputation_flags & FLAG_PEACE_FORCED == 0,
            can_set_inactive: true,
            reputation_index: Some(self.reputation_index),
            ..ReputationFaction::default()
        }
    }

    /// A header without reputation. INFERRED: headers are in the order of the expansion.
    pub(crate) fn header_row(&self) -> ReputationFaction {
        ReputationFaction {
            is_header: true,
            header_sort_value: self.expansion,
            can_toggle_at_war: false,
            can_set_inactive: false,
            ..self.neutral_row()
        }
    }
}

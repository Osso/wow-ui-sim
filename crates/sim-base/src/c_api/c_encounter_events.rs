//! Encounter records: the DB2 `EncounterEvent` rows of the client, under the
//! changes of the host.
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::spell_lookup::spell_exists;
use sim_data::encounter_events::{EncounterEventRow, PTR, RETAIL};
use std::collections::{BTreeMap, BTreeSet};

/// VERIFIED Forever Q8: these fields plus encounterEventID form the result.
/// The simulator stores encounterEventID as the map key. An `icon_file_id` of
/// zero reads as the icon of the spell. A dispel type is a bit of `icons`.
#[derive(Debug, Clone, Copy)]
pub struct EncounterEvent {
    pub enabled: bool,
    pub spell_id: u32,
    pub icon_file_id: u32,
    pub severity: u32,
    pub icons: u32,
}

/// The records of one environment. The native rows stay in static data; only
/// the changes of the host are stored here.
#[derive(Debug, Default)]
pub struct EncounterEvents {
    /// `Some` adds or replaces a record, `None` removes a native row.
    changes: BTreeMap<u32, Option<EncounterEvent>>,
}

impl EncounterEvents {
    pub fn get(&self, id: u32) -> Option<EncounterEvent> {
        match self.changes.get(&id) {
            Some(change) => *change,
            None => native_record(id),
        }
    }

    /// The record that `GetEventInfo` describes. VERIFIED (clean-room 264): a
    /// native row whose spell has no record gives nothing. A host record is
    /// always described.
    pub fn described(&self, id: u32) -> Option<EncounterEvent> {
        self.get(id)
            .filter(|row| self.changes.contains_key(&id) || spell_exists(row.spell_id))
    }

    pub fn insert(&mut self, id: u32, row: EncounterEvent) {
        self.changes.insert(id, Some(row));
    }

    pub fn remove(&mut self, id: u32) {
        self.changes.insert(id, None);
    }

    /// Ascending.
    pub fn ids(&self) -> BTreeSet<u32> {
        let mut ids: BTreeSet<u32> = native_rows().iter().map(|row| row.0).collect();
        for (&id, change) in &self.changes {
            if change.is_some() {
                ids.insert(id);
            } else {
                ids.remove(&id);
            }
        }
        ids
    }
}

/// VERIFIED (2026-12-25): the Mists, Era and Forever client tables have no
/// rows. Anniversary is INFERRED from Era; Wrath is UNKNOWN.
pub(crate) fn native_rows() -> &'static [EncounterEventRow] {
    match ACTIVE {
        ClientProfile::Retail => RETAIL,
        ClientProfile::Ptr => PTR,
        _ => &[],
    }
}

fn native_record(id: u32) -> Option<EncounterEvent> {
    let rows = native_rows();
    let index = rows.binary_search_by_key(&id, |row| row.0).ok()?;
    let (_, spell_id, severity, enabled, icons, icon_file_id) = rows[index];
    Some(EncounterEvent {
        enabled,
        spell_id,
        icon_file_id,
        severity,
        icons,
    })
}

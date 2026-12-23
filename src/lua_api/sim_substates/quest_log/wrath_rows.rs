//! Wrath quest-log rows: zone headers over the flat quest list.
//!
//! INFERRED: headers are zones in name order and quests keep their log order. Quests of
//! a collapsed zone move behind the visible rows, so a watched quest keeps an index
//! (Wrath `WatchFrame.lua` reads it). A quest without a zone has no header.

use super::{QuestLogEntry, QuestLogState};
use std::collections::BTreeSet;

/// Attributes of one quest that only the Wrath quest log reads.
#[derive(Debug, Clone, Default)]
pub struct WrathQuestRow {
    pub zone: Option<String>,
    pub tag: Option<String>,
    pub is_daily: bool,
    pub is_shareable: bool,
    pub reward_money: u32,
    /// `WorldMapArea` ID and dungeon floor of the quest objectives.
    pub map_area: Option<(i32, i32)>,
}

pub(crate) enum WrathRow<'a> {
    Header { zone: &'a str, collapsed: bool },
    Quest(&'a QuestLogEntry),
}

/// All rows. `visible` counts those the quest log lists; the rest are collapsed quests.
pub(crate) struct WrathRows<'a> {
    pub rows: Vec<WrathRow<'a>>,
    pub visible: usize,
}

impl QuestLogState {
    fn wrath_zone_quests<'a>(
        &'a self,
        zone: Option<&'a str>,
    ) -> impl Iterator<Item = WrathRow<'a>> {
        self.entries
            .iter()
            .filter(move |entry| entry.wrath.zone.as_deref() == zone)
            .map(WrathRow::Quest)
    }

    pub(crate) fn wrath_rows(&self) -> WrathRows<'_> {
        let zones: BTreeSet<&str> = self
            .entries
            .iter()
            .filter_map(|entry| entry.wrath.zone.as_deref())
            .collect();
        let mut rows: Vec<_> = self.wrath_zone_quests(None).collect();
        let mut hidden = Vec::new();
        for zone in zones {
            let collapsed = self.collapsed_zones.contains(zone);
            rows.push(WrathRow::Header { zone, collapsed });
            let quests = self.wrath_zone_quests(Some(zone));
            if collapsed {
                hidden.extend(quests);
            } else {
                rows.extend(quests);
            }
        }
        let visible = rows.len();
        rows.extend(hidden);
        WrathRows { rows, visible }
    }

    /// Quest at a one-based row. Header rows and unknown rows have none.
    pub(crate) fn wrath_quest_at(&self, row: usize) -> Option<&QuestLogEntry> {
        match self.wrath_rows().rows.get(row.checked_sub(1)?)? {
            WrathRow::Quest(entry) => Some(*entry),
            WrathRow::Header { .. } => None,
        }
    }

    /// One-based row of an active quest.
    pub(crate) fn wrath_row_of(&self, quest_id: i32) -> Option<usize> {
        self.wrath_rows()
            .rows
            .iter()
            .position(|row| matches!(row, WrathRow::Quest(entry) if entry.quest_id == quest_id))
            .map(|index| index + 1)
    }

    /// Zone of a header row or of a quest row.
    fn wrath_zone_at(&self, row: usize) -> Option<String> {
        match self.wrath_rows().rows.get(row.checked_sub(1)?)? {
            WrathRow::Header { zone, .. } => Some((*zone).to_owned()),
            WrathRow::Quest(entry) => entry.wrath.zone.clone(),
        }
    }

    /// One-based header row of the zone that holds the given row.
    pub(crate) fn wrath_header_row_of(&self, row: usize) -> Option<usize> {
        let wanted = self.wrath_zone_at(row)?;
        self.wrath_rows()
            .rows
            .iter()
            .position(|row| matches!(row, WrathRow::Header { zone, .. } if *zone == wanted))
            .map(|index| index + 1)
    }

    /// Row 0 changes every zone, as `ExpandQuestHeader(0)` does.
    pub(crate) fn set_wrath_collapsed(&mut self, row: usize, collapsed: bool) {
        let zones: Vec<String> = if row == 0 {
            self.entries
                .iter()
                .filter_map(|entry| entry.wrath.zone.clone())
                .collect()
        } else {
            self.wrath_zone_at(row).into_iter().collect()
        };
        for zone in zones {
            if collapsed {
                self.collapsed_zones.insert(zone);
            } else {
                self.collapsed_zones.remove(&zone);
            }
        }
    }
}

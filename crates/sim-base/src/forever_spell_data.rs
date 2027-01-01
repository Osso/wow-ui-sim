//! Selected Forever DB2 rows and their source-byte provenance.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

pub const SELECTED_IDS: &str = include_str!("../../../data/forever-spell-ids.txt");

/// One DB2 record and all byte ranges used to decode its columns.
pub struct SourceRow {
    pub spell_id: u32,
    pub record_id: u32,
    pub columns: BTreeMap<String, serde_json::Value>,
    pub source_ranges: Vec<Range<usize>>,
}

/// A decoded DB2 table. Ranges use offsets in the decompressed DB2 payload.
pub struct SourceTable {
    pub layout_hash: u32,
    pub unreadable_records: usize,
    pub zero_filled: Vec<Range<usize>>,
    pub rows: Vec<SourceRow>,
}

pub fn selected_ids() -> Result<BTreeSet<u32>, String> {
    let mut ids = BTreeSet::new();
    for line in SELECTED_IDS.lines() {
        let id = line
            .parse::<u32>()
            .map_err(|error| format!("invalid Forever spell ID {line:?}: {error}"))?;
        if !ids.insert(id) {
            return Err(format!("duplicate Forever spell ID {id}"));
        }
    }
    Ok(ids)
}

//! Saved rows and the header byte that follows each one.

use std::collections::{HashMap, VecDeque};

use crate::value::{EditModeKey, EditModeValue, lua_table_value_eq};

/// One saved account row with its Forever header byte (EM2: header byte when
/// type>=4, else 0), the row's interface style (VERIFIED item 61). The byte stays attached to the row through
/// SaveLayouts and deletion shifting.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct LayoutRow {
    pub(crate) value: EditModeValue,
    pub(crate) spec_byte: f64,
}

/// A row that Lua saved again without a change omits its nil fields.
impl PartialEq for LayoutRow {
    fn eq(&self, other: &Self) -> bool {
        self.spec_byte == other.spec_byte && lua_table_value_eq(&self.value, &other.value)
    }
}

impl LayoutRow {
    /// The manager copies `interfaceStyle` of the source preset into new rows.
    pub(crate) fn interface_style(&self) -> f64 {
        let field = self.value.field("interfaceStyle");
        field
            .and_then(EditModeValue::number)
            .unwrap_or(self.spec_byte)
    }
}

/// Storage positions in published visible order: Account rows first, then
/// Character rows only when game rule 14 exposes them.
pub(crate) fn visible_storage_order(rows: &[LayoutRow], rule_14: bool) -> Vec<usize> {
    let mut order: Vec<usize> = rows
        .iter()
        .enumerate()
        .filter(|(_, row)| row.value.layout_type() != Some(2.0))
        .map(|(position, _)| position)
        .collect();
    if rule_14 {
        order.extend(
            rows.iter()
                .enumerate()
                .filter(|(_, row)| row.value.layout_type() == Some(2.0))
                .map(|(position, _)| position),
        );
    }
    order
}

/// Saved Lua rows do not publish the header byte. Match each saved row
/// to an unused existing row occurrence in order; otherwise default 0.
pub(crate) fn match_spec_bytes(existing: &[LayoutRow], saved: &[EditModeValue]) -> Vec<f64> {
    let mut used = vec![false; existing.len()];
    saved
        .iter()
        .map(|value| take_spec_byte(existing, value, &mut used))
        .collect()
}

fn take_spec_byte(existing: &[LayoutRow], value: &EditModeValue, used: &mut [bool]) -> f64 {
    for (index, row) in existing.iter().enumerate() {
        if !used[index] && lua_table_value_eq(&row.value, value) {
            used[index] = true;
            return row.spec_byte;
        }
    }
    0.0
}

#[derive(Hash, Eq, PartialEq, Ord, PartialOrd)]
enum MatchKey {
    Nil,
    Bool(bool),
    Number(u64),
    String(String),
    Table(Vec<(MatchField, MatchKey)>),
}

#[derive(Hash, Eq, PartialEq, Ord, PartialOrd)]
enum MatchField {
    Number(u64),
    String(String),
}

fn match_number_key(number: f64) -> Option<u64> {
    if number.is_nan() {
        return None;
    }
    let normalized = if number == 0.0 { 0.0 } else { number };
    Some(normalized.to_bits())
}

fn match_key(value: &EditModeValue) -> Option<MatchKey> {
    match value {
        EditModeValue::Nil => Some(MatchKey::Nil),
        EditModeValue::Boolean(flag) => Some(MatchKey::Bool(*flag)),
        EditModeValue::Number(number) => match_number_key(*number).map(MatchKey::Number),
        EditModeValue::String(text) => Some(MatchKey::String(text.clone())),
        EditModeValue::Table(entries) => table_match_key(entries).map(MatchKey::Table),
    }
}

fn match_field(key: &EditModeKey) -> Option<MatchField> {
    match key {
        EditModeKey::Number(number) => match_number_key(*number).map(MatchField::Number),
        EditModeKey::String(text) => Some(MatchField::String(text.clone())),
    }
}

fn table_match_key(
    entries: &[(EditModeKey, EditModeValue)],
) -> Option<Vec<(MatchField, MatchKey)>> {
    let mut fields = Vec::new();
    for (key, value) in entries {
        if matches!(value, EditModeValue::Nil) {
            continue;
        }
        let field = match_field(key)?;
        fields.push((field, match_key(value)?));
    }
    fields.sort();
    Some(fields)
}

/// Index survivors once for deletion rematching so hidden rows do not
/// restart equality searches; first-unused order is preserved per key.
pub(crate) fn match_spec_bytes_indexed(existing: &[LayoutRow], saved: &[LayoutRow]) -> Vec<f64> {
    let mut queues = survivor_queues(existing);
    saved
        .iter()
        .map(|row| take_indexed_spec_byte(existing, &row.value, &mut queues))
        .collect()
}

fn survivor_queues(existing: &[LayoutRow]) -> HashMap<MatchKey, VecDeque<usize>> {
    let mut queues: HashMap<MatchKey, VecDeque<usize>> = HashMap::new();
    for (index, row) in existing.iter().enumerate() {
        if let Some(key) = match_key(&row.value) {
            queues.entry(key).or_default().push_back(index);
        }
    }
    queues
}

fn take_indexed_spec_byte(
    existing: &[LayoutRow],
    value: &EditModeValue,
    queues: &mut HashMap<MatchKey, VecDeque<usize>>,
) -> f64 {
    let Some(key) = match_key(value) else {
        return 0.0;
    };
    let Some(queue) = queues.get_mut(&key) else {
        return 0.0;
    };
    while let Some(index) = queue.pop_front() {
        let row = &existing[index];
        if lua_table_value_eq(&row.value, value) {
            return row.spec_byte;
        }
    }
    0.0
}

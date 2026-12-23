//! Saved rows and the header byte that follows each one.

use crate::value::{EditModeValue, lua_table_value_eq};

/// One saved row with the interface style of its file header, 0 without one (VERIFIED
/// items 61, 67c). The byte stays attached to the row through SaveLayouts and
/// deletion shifting.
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
/// Character rows unless game rule 14 hides them.
pub(crate) fn visible_storage_order(rows: &[LayoutRow], rule_14: bool) -> Vec<usize> {
    let mut order: Vec<usize> = rows
        .iter()
        .enumerate()
        .filter(|(_, row)| row.value.layout_type() != Some(2.0))
        .map(|(position, _)| position)
        .collect();
    if !rule_14 {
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

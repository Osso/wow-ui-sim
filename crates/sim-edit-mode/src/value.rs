//! Lua-independent layout values and their equality.

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum EditModeKey {
    Number(f64),
    String(String),
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum EditModeValue {
    Nil,
    Boolean(bool),
    Number(f64),
    String(String),
    Table(Vec<(EditModeKey, EditModeValue)>),
}

impl EditModeValue {
    pub fn array(values: Vec<Self>) -> Self {
        Self::Table(
            values
                .into_iter()
                .enumerate()
                .map(|(index, value)| (EditModeKey::Number((index + 1) as f64), value))
                .collect(),
        )
    }

    pub(crate) fn object<const N: usize>(fields: [(&str, Self); N]) -> Self {
        Self::Table(
            fields
                .into_iter()
                .map(|(key, value)| (EditModeKey::String(key.to_owned()), value))
                .collect(),
        )
    }

    pub fn field(&self, name: &str) -> Option<&Self> {
        let Self::Table(entries) = self else {
            return None;
        };
        entries.iter().find_map(|(key, value)| match key {
            EditModeKey::String(key) if key == name => Some(value),
            _ => None,
        })
    }

    pub(crate) fn field_mut(&mut self, name: &str) -> Option<&mut Self> {
        let Self::Table(entries) = self else {
            return None;
        };
        entries.iter_mut().find_map(|(key, value)| match key {
            EditModeKey::String(key) if key == name => Some(value),
            _ => None,
        })
    }

    pub(crate) fn number(&self) -> Option<f64> {
        match self {
            Self::Number(value) => Some(*value),
            _ => None,
        }
    }

    pub(crate) fn text(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub(crate) fn layout_type(&self) -> Option<f64> {
        self.field("layoutType").and_then(EditModeValue::number)
    }

    pub(crate) fn table_values(self) -> Option<Vec<EditModeValue>> {
        let Self::Table(entries) = self else {
            return None;
        };
        let mut values: Vec<_> = entries
            .into_iter()
            .filter_map(|(key, value)| match key {
                EditModeKey::Number(index) if index >= 1.0 && index.fract() == 0.0 => {
                    Some((index, value))
                }
                _ => None,
            })
            .collect();
        values.sort_by(|left, right| left.0.total_cmp(&right.0));
        Some(values.into_iter().map(|(_, value)| value).collect())
    }
}

pub(crate) fn setting_record(setting: f64, value: f64) -> EditModeValue {
    EditModeValue::object([
        ("setting", EditModeValue::Number(setting)),
        ("value", EditModeValue::Number(value)),
    ])
}

/// Compare decoded and Lua-round-tripped values, treating an explicit Nil
/// field and an absent field as the same (Lua tables omit nil values).
pub(crate) fn lua_table_value_eq(left: &EditModeValue, right: &EditModeValue) -> bool {
    match (left, right) {
        (EditModeValue::Boolean(a), EditModeValue::Boolean(b)) => a == b,
        (EditModeValue::Number(a), EditModeValue::Number(b)) => a == b,
        (EditModeValue::String(a), EditModeValue::String(b)) => a == b,
        (EditModeValue::Nil, EditModeValue::Nil) => true,
        (EditModeValue::Table(a), EditModeValue::Table(b)) => table_entries_eq(a, b),
        _ => false,
    }
}

fn table_entries_eq(
    left: &[(EditModeKey, EditModeValue)],
    right: &[(EditModeKey, EditModeValue)],
) -> bool {
    let left: Vec<_> = left
        .iter()
        .filter(|(_, value)| !matches!(value, EditModeValue::Nil))
        .collect();
    let right: Vec<_> = right
        .iter()
        .filter(|(_, value)| !matches!(value, EditModeValue::Nil))
        .collect();
    left.len() == right.len()
        && left.iter().all(|(left_key, left_value)| {
            right.iter().any(|(right_key, right_value)| {
                keys_eq(left_key, right_key) && lua_table_value_eq(left_value, right_value)
            })
        })
}

fn keys_eq(left: &EditModeKey, right: &EditModeKey) -> bool {
    match (left, right) {
        (EditModeKey::Number(a), EditModeKey::Number(b)) => a == b,
        (EditModeKey::String(a), EditModeKey::String(b)) => a == b,
        _ => false,
    }
}

//! The systems and system indexes that a client accepts in a layout.

use crate::EditModeProfile;
use crate::value::EditModeValue;

impl EditModeProfile {
    /// VERIFIED (item 71). INFERRED: Era and Anniversary follow Mists.
    const fn highest_system(self) -> f64 {
        match self {
            Self::Retail => 26.0,
            Self::Classic => 24.0,
            Self::Ptr | Self::WowForever => 30.0,
        }
    }

    /// The highest one-based index of a system, `None` for a system without indexes.
    fn highest_index(self, system: f64) -> Option<f64> {
        let has_end_caps = matches!(self, Self::Ptr | Self::WowForever);
        match system as u8 {
            0 => Some(13.0),
            3 => Some(8.0),
            6 => Some(3.0),
            15 => Some(2.0),
            20 | 22 => Some(4.0),
            26 if has_end_caps => Some(2.0),
            29 if has_end_caps => Some(3.0),
            _ => None,
        }
    }

    /// VERIFIED (item 71): files and SaveLayouts use the same check. A row that fails is
    /// dropped without a report and the rest of the layout stays.
    fn accepts_system(self, row: &EditModeValue) -> bool {
        let system = row.field("system").and_then(EditModeValue::number);
        let Some(system) = system.filter(|id| (0.0..=self.highest_system()).contains(id)) else {
            return false;
        };
        let index = row.field("systemIndex").and_then(EditModeValue::number);
        match (self.highest_index(system), index) {
            (Some(highest), Some(index)) => (1.0..=highest).contains(&index),
            (None, None) => true,
            _ => false,
        }
    }

    pub(crate) fn accepted_systems(self, rows: Vec<EditModeValue>) -> EditModeValue {
        let accepted = rows.into_iter().filter(|row| self.accepts_system(row));
        EditModeValue::array(accepted.collect())
    }
}

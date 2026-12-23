//! Client differences in active-layout selection.

use crate::EditModeProfile;

pub(crate) struct SelectionRules {
    /// One bank of slots per interface style. Only layouts of the current style
    /// are published, and the default is the preset of that style. `SetActiveLayout`
    /// then compares the slot, or the default when unset, before the published remap;
    /// with one bank it compares the published layout.
    pub per_interface_style: bool,
    /// Published 0-based for an unset slot or a missing layout. Clients with
    /// `per_interface_style` use the experience-preset byte instead.
    pub default_slot: i32,
    /// Published without a valid specialization. `None` reads the nearest slot.
    pub without_specialization: Option<i32>,
}

impl EditModeProfile {
    pub(crate) const fn selection_rules(self) -> SelectionRules {
        match self {
            // VERIFIED (items 55, 65). UNKNOWN: the published layout without a
            // valid specialization.
            Self::Retail => SelectionRules {
                per_interface_style: false,
                default_slot: 0,
                without_specialization: None,
            },
            // VERIFIED (items 61, 67a).
            Self::WowForever => SelectionRules {
                per_interface_style: true,
                default_slot: 0,
                without_specialization: Some(0),
            },
            // VERIFIED (item 66c). INFERRED from Forever: without a specialization.
            Self::Ptr => SelectionRules {
                per_interface_style: true,
                default_slot: 0,
                without_specialization: Some(0),
            },
            // VERIFIED on Mists (item 66c). INFERRED: Era and Anniversary follow Mists.
            Self::Classic => SelectionRules {
                per_interface_style: false,
                default_slot: 1,
                without_specialization: Some(0),
            },
        }
    }
}

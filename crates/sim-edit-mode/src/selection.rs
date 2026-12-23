//! Client differences in active-layout selection.

use crate::EditModeProfile;

/// The value that `SetActiveLayout` compares with the requested slot. An equal
/// slot writes nothing.
#[derive(Clone, Copy)]
pub(crate) enum ComparedSlot {
    /// The stored slot, -1 when unset.
    Stored,
    /// The stored slot, or the default when unset; before the published remap.
    StoredOrDefault,
    /// The slot that `GetLayouts` publishes.
    Published,
}

pub(crate) struct SelectionRules {
    /// One bank of slots per interface style. Only layouts of the current style
    /// are published, and the default is the preset of that style.
    pub per_interface_style: bool,
    /// Published 0-based for an unset slot or a missing layout. Clients with
    /// `per_interface_style` use the experience-preset byte instead.
    pub default_slot: i32,
    /// Published without a valid specialization. `None` reads the nearest slot.
    pub without_specialization: Option<i32>,
    pub compared: ComparedSlot,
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
                compared: ComparedSlot::Published,
            },
            // VERIFIED (item 61).
            Self::WowForever => SelectionRules {
                per_interface_style: true,
                default_slot: 0,
                without_specialization: Some(0),
                compared: ComparedSlot::Stored,
            },
            // VERIFIED (item 66c). INFERRED from Forever: without a specialization.
            Self::Ptr => SelectionRules {
                per_interface_style: true,
                default_slot: 0,
                without_specialization: Some(0),
                compared: ComparedSlot::StoredOrDefault,
            },
            // VERIFIED on Mists (item 66c). INFERRED: Era and Anniversary follow Mists.
            Self::Classic => SelectionRules {
                per_interface_style: false,
                default_slot: 1,
                without_specialization: Some(0),
                compared: ComparedSlot::Published,
            },
        }
    }
}

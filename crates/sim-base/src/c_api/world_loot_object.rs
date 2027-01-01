use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct WorldLootObject {
    pub unit_token: String,
    pub inventory_type: i32,
    pub at_max_quality: bool,
    pub is_upgrade: bool,
    pub distance_squared: f64,
    pub in_range: bool,
    /// Spell whose tooltip the world-cursor getters publish for this record.
    /// `None` until a host supplies a tooltip identity.
    pub spell_id: Option<u32>,
    /// Item whose tooltip the world-cursor getters publish for this record.
    /// `None` until a host supplies a tooltip identity.
    pub item_id: Option<u32>,
    /// Whether this record is the one under the world cursor. Selection is
    /// explicit host state; it also requires a tooltip identity to publish.
    pub under_cursor: bool,
}

impl WorldLootObject {
    pub fn new(unit_token: &str, inventory_type: i32) -> Self {
        Self {
            unit_token: unit_token.to_string(),
            inventory_type,
            at_max_quality: false,
            is_upgrade: false,
            distance_squared: 0.0,
            in_range: false,
            spell_id: None,
            item_id: None,
            under_cursor: false,
        }
    }
}

#[derive(Default)]
pub struct WorldLootObjects {
    #[cfg(ptr_forever_api)]
    pub gamepad_auto_loot: Option<bool>,
    pub objects: HashMap<String, WorldLootObject>,
    pub clicks: Vec<(String, bool)>,
}
pub fn is_equippable_spell_slot(slot: i32) -> bool {
    matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) && matches!(slot, 212 | 213 | 216 | 217)
}

/// One `CooldownViewerCooldown` (CooldownViewerDocumentation.lua).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CooldownViewerCooldown {
    pub cooldown_id: i32,
    pub spell_id: Option<i32>,
    pub spell_category_id: Option<i32>,
    pub override_spell_id: Option<i32>,
    pub override_tooltip_spell_id: Option<i32>,
    /// 1-based inventory slot (`luaIndex`).
    pub equip_slot: Option<i32>,
    /// 1-based buff slot (`luaIndex`).
    pub buff_slot: Option<i32>,
    pub linked_spell_ids: Vec<i32>,
    pub self_aura: bool,
    pub has_aura: bool,
    pub charges: bool,
    pub is_known: bool,
    pub is_invisible: bool,
    /// `Enum.CooldownSetSpellFlags` bitmask.
    pub flags: i32,
    /// `Enum.CooldownViewerCategory` value.
    pub category: i32,
    /// INFERRED host-declared alert capabilities, not derived from flags/categories.
    pub valid_alert_types: Vec<u8>,
}

/// Supplied `GroupBuffItem`; Retail omits `displaySpellID` from its records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupBuffItem {
    pub spell_id: i32,
    pub display_spell_id: Option<i32>,
    pub name: String,
    pub icon_id: u32,
    pub flags: i32,
    pub is_known: bool,
}

/// Explicit host availability, not a class/spec eligibility inference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CooldownViewerAvailability {
    pub is_available: bool,
    pub failure_reason: String,
}

impl Default for CooldownViewerAvailability {
    fn default() -> Self {
        Self {
            is_available: false,
            failure_reason: "Availability not supplied".to_owned(),
        }
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[derive(Debug, Clone, Default)]
pub struct PvpTalentInfoRecord {
    pub talent_id: i32,
    pub name: String,
    /// VERIFIED (R88eu): the legacy global returns an icon value or nil.
    pub icon: Option<u32>,
    pub selected: bool,
    pub available: bool,
    pub spell_id: u32,
    /// VERIFIED (R88eu): the legacy global returns an unlocked flag or nil.
    pub unlocked: Option<bool>,
    /// INFERRED R88eu: the legacy global returns tier; absent host input defaults to zero.
    pub tier: i32,
    /// INFERRED R88eu: the legacy global returns column; absent host input defaults to zero.
    pub column: i32,
    pub known: bool,
    pub granted_by_aura: bool,
    pub dependencies_unmet: bool,
    pub dependencies_unmet_reason: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct PvpTalentState {
    pub can_use: bool,
    pub failure_reason: String,
    pub has_unspent_slot: bool,
    pub has_new_talent: bool,
    /// Simulator-session lock set; native lifetime and persistence are unknown.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub locked_talent_ids: std::collections::HashSet<i32>,
    /// Selected talent of each slot, in slot order.
    #[cfg(modern_retail_api)]
    pub selected_talent_ids: Vec<Option<i32>>,
    /// Host-supplied slot unlock levels, keyed by talent slot.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub slot_unlock_levels: std::collections::HashMap<i32, i32>,
    /// Forever host-supplied PvP talent unlock levels, keyed by talent ID.
    #[cfg(feature = "client-wowforever")]
    pub talent_unlock_levels: std::collections::HashMap<i32, i32>,
    /// Forever host-supplied slot records, keyed by slot index.
    #[cfg(feature = "client-wowforever")]
    pub slot_infos:
        std::collections::HashMap<i32, super::c_tooltip_info_pvp_talent::PvpTalentSlotInput>,
    /// Host-supplied inspected talent IDs, keyed by unit token and slot.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub inspect_selected_talent_ids: std::collections::HashMap<(String, i32), i32>,
    /// Host-supplied `GetPvpTalentInfo` records; no records are seeded.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub info_by_id: std::collections::HashMap<i32, PvpTalentInfoRecord>,
}

// INFERRED: preserve the existing scenario seed, not a universal native ID.
pub(crate) const DEFAULT_SPEC_ACTIVATION_SPELL_ID: u32 = 200749;

#[cfg(modern_retail_api)]
pub mod forever_groups;

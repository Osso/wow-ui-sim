#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::SimState;
#[cfg(feature = "retail-12-1-5")]
use std::collections::HashMap;

#[cfg(feature = "retail-12-1-5")]
include!("c_tooltip_info_pvp_talent_data.rs");
#[cfg(feature = "retail-12-1-5")]
pub const TALENT_POSITION_COUNT: i32 = 4;

#[cfg(feature = "retail-12-1-5")]
/// One catalogued PvP talent row plus host-supplied eligibility and grant outcomes.
#[derive(Clone, Debug, Default)]
pub struct PvpTalentTooltipRecord {
    pub spell_id: u32,
    pub overrides_spell_id: u32,
    /// Host-supplied `LevelRequired`; zero disables the early level message.
    pub level_required: i32,
    pub spec_id: u32,
    /// Category positions accepted by the external eligibility helper.
    pub category_position_mask: u8,
    /// Optional result from the external talent-eligibility helper by zero-based
    /// talent position. Missing results leave that helper outcome unmodelled.
    pub eligibility_by_position: HashMap<i32, bool>,
    /// The host confirms the native item-grant rejection predicate.
    pub grant_rejected_by_item: bool,
    /// Candidate item from the host's local effect scan.
    pub granted_item_id: Option<u32>,
    /// True only when the host confirms the essence lookup succeeded.
    pub granted_by_essence: bool,
    /// External eligibility helper reports its later level gate failed.
    pub eligibility_level_failed: bool,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
/// Host-supplied values with the pinned PvpTalentSlotInfo shape.
#[derive(Clone, Debug)]
pub struct PvpTalentSlotInput {
    pub enabled: bool,
    pub level: i32,
    pub available_talent_ids: Vec<i32>,
}

#[cfg(feature = "retail-12-1-5")]
/// Host inputs used by the Retail PvP talent tooltip producer.
#[derive(Clone, Debug)]
pub struct PvpTalentTooltipInputs {
    pub catalog: HashMap<i32, PvpTalentTooltipRecord>,
    /// Zero-based active group. `GetActiveSpecGroup` publishes this plus one.
    pub active_group_index: usize,
    /// Valid local groups and their four selected talent IDs. A missing group
    /// has no local membership context.
    pub groups: HashMap<usize, [Option<i32>; TALENT_POSITION_COUNT as usize]>,
    /// Resolved spell outcomes supplied by the host; absent entries mean identity.
    pub resolved_spell_ids: HashMap<u32, u32>,
    /// None leaves the eligibility result unmodelled; not a native default.
    pub rest_permission: Option<bool>,
    /// One-based UI slot records; selected IDs come from `groups`.
    pub slots: HashMap<usize, PvpTalentSlotInput>,
    /// Granting items in the inspected-unit context, keyed by GUID and talent ID.
    pub inspect_grant_item_ids: HashMap<(String, i32), u32>,
}

#[cfg(feature = "retail-12-1-5")]
impl Default for PvpTalentTooltipInputs {
    fn default() -> Self {
        let catalog = ROWS
            .iter()
            .map(
                |&(
                    talent_id,
                    spell_id,
                    overrides_spell_id,
                    level_required,
                    category_position_mask,
                    spec_id,
                )| {
                    (
                        talent_id,
                        PvpTalentTooltipRecord {
                            spell_id,
                            overrides_spell_id,
                            level_required,
                            spec_id,
                            category_position_mask,
                            ..PvpTalentTooltipRecord::default()
                        },
                    )
                },
            )
            .collect();
        Self {
            catalog,
            active_group_index: 0,
            groups: HashMap::new(),
            resolved_spell_ids: HashMap::new(),
            rest_permission: None,
            slots: HashMap::new(),
            inspect_grant_item_ids: HashMap::new(),
        }
    }
}

/// The unlock level of a slot, 0 to 3. VERIFIED base rows of `PvpTalentSlotUnlock` on Retail and PTR
/// (clean room answer 656, Q18); INFERRED: the bit of a row is the slot. Forever has no rows.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub fn slot_unlock_level(sim: &SimState, slot: i32) -> Option<i32> {
    const BASE_LEVELS: &[i32] = if cfg!(feature = "client-wowforever") {
        &[]
    } else {
        &[10, 20, 30, 40]
    };
    let supplied = sim.pvp_talents.slot_unlock_levels.get(&slot);
    let index = usize::try_from(slot).ok();
    supplied
        .or_else(|| index.and_then(|index| BASE_LEVELS.get(index)))
        .filter(|_| sim.player.present)
        .copied()
}

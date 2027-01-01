//! Explicit legacy consumer inputs. Skill storage is shared with Era/Anniversary;
//! other projections remain Wrath-only. Empty inputs are simulator policy.
use std::collections::{HashMap, HashSet};

pub use super::legacy_skills::Skill;

/// INFERRED simulator inputs, not authenticated native cache initialization.
#[cfg(feature = "client-wrath")]
#[derive(Debug)]
pub struct CalendarContext {
    pub player_present: bool,
    /// 0=base, 1=Burning Crusade, 2=Wrath.
    pub account_expansion: u8,
    pub action_pending: bool,
    /// INFERRED cached substitute for the native throttle CVar's unknown public name.
    pub invite_throttle_bypass: bool,
    /// Milliseconds on the existing GetTime monotonic clock; zero means no invite.
    pub last_invite_time_ms: u64,
    /// One-based choice of `CalendarEventGetRepeatOptions`; 0 before the editor sets it.
    pub repeat_option: u8,
}

#[cfg(feature = "client-wrath")]
impl Default for CalendarContext {
    fn default() -> Self {
        Self {
            player_present: true,
            account_expansion: 2,
            action_pending: false,
            invite_throttle_bypass: false,
            last_invite_time_ms: 0,
            repeat_option: 0,
        }
    }
}

#[cfg(feature = "client-wrath")]
impl CalendarContext {
    const INVITE_THROTTLE_MS: u64 = 2000;

    /// Native read-only predicate; an explicit clock value makes boundary tests exact.
    pub fn can_send_invite_at(&self, now_ms: u64) -> bool {
        if self.action_pending {
            return false;
        }
        if self.invite_throttle_bypass {
            return true;
        }
        let never_invited = self.last_invite_time_ms == 0;
        let elapsed_ms = now_ms.wrapping_sub(self.last_invite_time_ms);
        never_invited || elapsed_ms >= Self::INVITE_THROTTLE_MS
    }
}

/// Supplied talent-count caches; defaults are INFERRED simulator initialization.
#[cfg(feature = "client-wrath")]
#[derive(Debug)]
pub struct TalentGroupCounts {
    pub player: u32,
    pub inspected: u32,
    pub pet_tab_present: bool,
    pub pet_tab_count: u32,
}

#[cfg(feature = "client-wrath")]
impl Default for TalentGroupCounts {
    fn default() -> Self {
        Self {
            player: 1,
            inspected: 1,
            pet_tab_present: false,
            pet_tab_count: 0,
        }
    }
}

/// Native fresh filter masks/selection are all sentinel FFFFFFFF.
#[cfg(feature = "client-wrath")]
#[derive(Debug)]
pub struct TradeSkillFilters {
    pub subclass_mask: u32,
    pub selected_subclass: u32,
    pub inventory_mask: u32,
}

#[cfg(feature = "client-wrath")]
impl Default for TradeSkillFilters {
    fn default() -> Self {
        Self {
            subclass_mask: u32::MAX,
            selected_subclass: u32::MAX,
            inventory_mask: u32::MAX,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Landmark {
    pub name: String,
    pub description: String,
    pub texture_index: i32,
    pub x: f64,
    pub y: f64,
    pub map_link_id: i32,
}
#[derive(Clone, Debug)]
pub struct Battlefield {
    pub name: String,
    pub description: String,
    /// Separate explicit input: never copied from max_players.
    pub max_group: i32,
}
/// Explicit host creature-cache input, not journal IDs or native default metadata.
#[derive(Clone, Debug)]
pub struct CompanionMetadata {
    pub creature_id: u32,
    pub name: Option<String>,
    pub icon_path: Option<String>,
    pub active: bool,
}

/// Host-supplied SpellHistory node in native Head/Next order (req-13).
/// Milliseconds use the wrapping unsigned 32-bit game clock.
#[derive(Clone, Debug, Default)]
pub struct CompanionRecovery {
    pub spell_id: u32,
    pub item_id: u32,
    pub time_ms: u32,
    pub recovery_ms: u32,
    pub on_hold: bool,
    pub category: i32,
    pub category_time_ms: u32,
    pub category_recovery_ms: u32,
    pub start_recovery_category: i32,
    pub start_recovery_ms: u32,
}

/// Frame IDs of one player arrow, of the effect around it and of its texture.
#[cfg(feature = "client-wrath")]
#[derive(Clone, Copy, Debug)]
pub struct PlayerArrows {
    pub arrow: u64,
    pub effect: u64,
    pub texture: u64,
}

#[derive(Debug, Default)]
pub struct WrathLegacyState {
    /// Cached zero-based dual-spec groups, not class specialization indices.
    /// INFERRED simulator default: one talent group; native initialization unproved.
    #[cfg(feature = "client-wrath")]
    pub player_talent_group: u32,
    #[cfg(feature = "client-wrath")]
    pub inspected_talent_group: u32,
    #[cfg(feature = "client-wrath")]
    pub talent_group_counts: TalentGroupCounts,
    /// The player arrows that the client created, by the name of the arrow.
    #[cfg(feature = "client-wrath")]
    pub map_arrows: HashMap<&'static str, PlayerArrows>,
    #[cfg(feature = "client-wrath")]
    pub raid_browser: super::wrath_raid_browser::RaidBrowser,
    #[cfg(feature = "client-wrath")]
    pub server_lists: super::wrath_server_lists::WrathServerLists,
    #[cfg(feature = "client-wrath")]
    pub calendar: CalendarContext,
    #[cfg(feature = "client-wrath")]
    pub arena_teams: super::wrath_arena_teams::model::ArenaTeams,
    #[cfg(feature = "client-wrath")]
    pub trade_skill_filters: TradeSkillFilters,
    /// Faction IDs that the player moved to the inactive list.
    pub inactive_factions: HashSet<u32>,
    pub inactive_header_collapsed: bool,
    pub skills: Vec<Skill>,
    /// Zero denotes no selection; otherwise one-based into skills.
    pub selected_skill: usize,
    /// Explicit legacy (continent, zone) key; not a retail uiMapID.
    pub selected_map: (i32, i32),
    /// Zero-based floor of a selected map that has floors.
    pub selected_floor: i32,
    pub landmarks: HashMap<(i32, i32), Vec<Landmark>>,
    pub battlefields: Vec<Battlefield>,
    /// Explicit eligibility IDs in the shared mount/species identity domain.
    pub eligible_mounts: HashSet<i32>,
    pub eligible_critters: HashSet<i32>,
    /// Spell -> supplied creature metadata; empty until the host supplies it.
    /// Native metadata for the default mount catalog is unresolved.
    pub companion_metadata: HashMap<u32, CompanionMetadata>,
    /// Host-supplied species -> companion spell join; no inferred journal identities.
    pub critter_spells: HashMap<i32, u32>,
    /// Explicit host absence; false is simulator initialization, not native evidence.
    pub companion_player_absent: bool,
    /// Host SpellCategory record flags; bit 0x2 permits shared-category recovery.
    pub spell_category_flags: HashMap<i32, u32>,
    /// Ordered host history for companion cooldowns; empty until supplied.
    /// Separate from the generic spell API model, which lacks history-node fields.
    pub companion_recovery_history: Vec<CompanionRecovery>,
    /// Supplied spell effects 78/47; generated spell data lacks effect kinds.
    pub cooldown_excluded_spells: HashSet<u32>,
    /// Supplied start-recovery membership, distinct from ordinary categories.
    pub spell_start_recovery_categories: HashMap<u32, i32>,
}

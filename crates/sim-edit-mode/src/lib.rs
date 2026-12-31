//! Edit Mode account cache, saved layouts and active-layout selection.
//!
//! The host supplies cache text, enum values, the player's spec slot and
//! whether game rule 14 hides Character layouts.

mod account_settings;
mod decode;
mod selection;
mod spec_bytes;
mod state;
mod system_index;
mod value;

pub use account_settings::default_account_settings;
pub use state::{
    AbsentCaches, CacheLoad, CacheText, EditModeAccountCopy, EditModeCacheState,
    EditModeCharacterCopy, ImportProblems, LayoutContext, LayoutSnapshot,
};
pub use value::{EditModeKey, EditModeValue};

/// Client differences in cache grammar, preset count and selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditModeProfile {
    Retail,
    Ptr,
    Classic,
    WowForever,
}

impl EditModeProfile {
    /// VERIFIED (EM2): the shipped preset enums declare 3 layouts on Forever
    /// and PTR, and 2 on Retail.
    pub fn preset_count(self) -> f64 {
        match self {
            Self::Ptr | Self::WowForever => 3.0,
            Self::Retail | Self::Classic => 2.0,
        }
    }
}

use crate::client_profile::{ACTIVE, ClientProfile};

/// Session-local mount filter masks initialized from the mount catalog.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MountFilters {
    valid_sources: u32,
    collected: u32,
    sources: u32,
    types: u32,
    login_initialized: bool,
}

fn bit(index: i32) -> u32 {
    let index = if ACTIVE == ClientProfile::WowForever {
        match index.checked_sub(1) {
            Some(index) => index,
            None => return 0,
        }
    } else {
        index
    };
    u32::try_from(index)
        .ok()
        .and_then(|i| 1u32.checked_shl(i))
        .unwrap_or(0)
}

impl MountFilters {
    const DEFAULT_TYPES: u32 = 0x1f;

    pub fn from_mounts(mounts: &[crate::lua_api::state_types::MountData]) -> Self {
        let valid_sources = mounts.iter().fold(0, |mask, mount| {
            mask | bit(Self::source_index(mount.source_type))
        });
        let mut filters = Self {
            valid_sources,
            ..Self::default()
        };
        // INFERRED: preserve the existing Forever full-list initial scenario.
        // R88h227 establishes reset masks, but first-open state is UNKNOWN.
        if ACTIVE == ClientProfile::WowForever {
            filters.reset(false);
        }
        filters
    }

    // INFERRED: the supplied catalog has zero-based source types, while the
    // selected Forever menu labels Drop/Quest/Vendor/Profession as 1..4.
    pub fn source_index(source_type: i32) -> i32 {
        if ACTIVE == ClientProfile::WowForever {
            source_type.saturating_add(1)
        } else {
            source_type
        }
    }

    pub fn valid_source(&self, index: i32) -> bool {
        self.valid_sources & bit(index) != 0
    }
    pub fn valid_type(index: i32) -> bool {
        if ACTIVE == ClientProfile::WowForever {
            (1..=5).contains(&index)
        } else {
            bit(index) != 0 && index != 3
        }
    }
    fn default_collected(collected_only: bool) -> u32 {
        if ACTIVE == ClientProfile::WowForever && collected_only {
            1
        } else {
            3
        }
    }
    pub fn is_default(&self, collected_only: bool) -> bool {
        self.collected == Self::default_collected(collected_only)
            && self.sources == self.valid_sources & 0xfff
            && self.types == Self::DEFAULT_TYPES
    }
    /// INFERRED (R88h70 pending): the gameplay login fixture initializes filters
    /// once; the native masks themselves start empty. MountCollection.lua:192
    /// registers a manual reset callback, not an initial reset.
    pub fn initialize_login(&mut self) {
        if !self.login_initialized {
            self.reset(false);
            self.login_initialized = true;
        }
    }
    pub fn reset(&mut self, collected_only: bool) {
        self.collected = Self::default_collected(collected_only);
        self.sources = self.valid_sources & 0xfff;
        self.types = Self::DEFAULT_TYPES;
    }
    pub fn collected(&self, index: i32) -> bool {
        (0..4).contains(&index) && self.collected & bit(index) != 0
    }
    pub fn source(&self, index: i32) -> bool {
        self.valid_source(index) && self.sources & bit(index) != 0
    }
    /// Whether the source filters show a mount with this source type. INFERRED: the menu has no
    /// row for source type -1 ("no source"), so its rows cannot hide such a mount.
    pub fn shows_source(&self, source_type: i32) -> bool {
        source_type < 0 || self.source(Self::source_index(source_type))
    }
    pub fn mount_type(&self, index: i32) -> bool {
        self.types & bit(index) != 0
    }
    pub fn set_collected(&mut self, index: i32, checked: bool) {
        update(&mut self.collected, bit(index), checked);
    }
    pub fn set_source(&mut self, index: i32, checked: bool) {
        if self.valid_source(index) {
            update(&mut self.sources, bit(index), checked);
        }
    }
    pub fn set_type(&mut self, index: i32, checked: bool) {
        update(&mut self.types, bit(index), checked);
    }
    pub fn all_sources(&mut self, checked: bool) {
        self.sources = if checked {
            self.valid_sources & 0xfff
        } else {
            0
        };
    }
    pub fn all_types(&mut self, checked: bool) {
        self.types = if checked { Self::DEFAULT_TYPES } else { 0 };
    }
}

fn update(mask: &mut u32, bit: u32, checked: bool) {
    if checked {
        *mask |= bit;
    } else {
        *mask &= !bit;
    }
}

#[cfg(feature = "client-mists")]
pub(crate) mod medals;
#[cfg(feature = "client-mists")]
pub mod records;
pub mod scenario;
pub mod timers;
use std::collections::BTreeMap;

/// Client affix array capacity: the getter fills a fixed four-slot array and
/// stops at the first zero slot (decomp answer, 12.1.5).
const ACTIVE_KEYSTONE_AFFIX_SLOTS: usize = 4;

/// Client keystone globals behind `GetActiveKeystoneInfo`: the key level, a
/// fixed four-slot affix array and the charged byte. The client has exactly
/// three writers for them and no reader derives one from another, so they are
/// stored apart from the run bookkeeping. A run start applies the decoded
/// values; two complementary reset routines store zero; nothing else writes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActiveKeystone {
    pub level: i32,
    pub affixes: [i32; ACTIVE_KEYSTONE_AFFIX_SLOTS],
    pub charged: bool,
}

impl ActiveKeystone {
    /// Applicator: copy the decoded run values into the four client slots.
    pub fn applied(level: i32, affixes: &[i32], charged: bool) -> Self {
        let mut slots = [0; ACTIVE_KEYSTONE_AFFIX_SLOTS];
        for (slot, id) in slots.iter_mut().zip(affixes) {
            *slot = *id;
        }
        Self {
            level,
            affixes: slots,
            charged,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ActiveRun {
    pub map_id: i32,
    pub event_map_id: i32,
    pub level: i32,
    pub affixes: Vec<i32>,
    pub charged: bool,
    pub deaths: i32,
    pub time_lost: f64,
}

#[derive(Debug, Clone)]
pub struct MapInfo {
    pub name: String,
    pub id: i32,
    pub time_limit: f64,
    pub texture: Option<f64>,
    pub background: f64,
    pub map_id: i32,
}

#[derive(Debug, Default)]
pub struct ChallengeState {
    pub active: Option<ActiveRun>,
    pub resettable: bool,
    pub active_keystone: ActiveKeystone,
    /// Host-supplied scaling rows used by `GetPowerLevelDamageHealthMod`.
    pub power_level_mods: BTreeMap<i32, (f64, f64)>,
    pub maps: BTreeMap<i32, MapInfo>,
    /// Medal limits by challenge ID.
    #[cfg(feature = "client-mists")]
    pub medal_limits: BTreeMap<i32, medals::MedalLimits>,
    #[cfg(feature = "client-mists")]
    pub records: records::ChallengeRecords,
    pub timers: BTreeMap<i32, timers::ElapsedTimer>,
    pub criteria: BTreeMap<i32, Vec<scenario::Criterion>>,
    /// Supplied scenario criteria visibility; `false` (default) keeps criteria shown.
    pub criteria_hidden: bool,
}

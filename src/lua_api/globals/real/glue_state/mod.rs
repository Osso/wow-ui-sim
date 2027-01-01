//! R88ad.7-10 Glue host state (VERIFIED Retail 12.1.5.70688, INFERRED other clients).
//!
//! Every default here is an empty host input unless the field documents
//! verified native image initialization. See `docs/specs/glue-state-r88ad.md`.

use crate::lua_api::WowLuaEnv;
use rilua::LuaResult;
use std::collections::BTreeSet;

mod account;
mod audio;
mod background;
#[cfg(modern_retail_api)]
pub(super) mod groups;
mod server;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod undelete;

/// Character groups of the list on Retail, PTR and Forever.
#[cfg(modern_retail_api)]
pub(crate) fn register_groups(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<()> {
    groups::register(state)
}

/// Mists, and INFERRED the other Classic clients, have their own usage texts.
const CLASSIC: bool = !cfg!(modern_retail_api);

/// The Classic clients raise the plain usage text, without the argument number (VERIFIED Mists,
/// answers 424 and 433).
fn in_client_form<T>(result: LuaResult<T>, usage: &str) -> LuaResult<T> {
    if CLASSIC {
        result.map_err(|_| rilua::runtime_error(usage.to_string()))
    } else {
        result
    }
}

pub(crate) fn register(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<()> {
    account::register(state)?;
    server::register(state)?;
    background::register(state)?;
    audio::register(state)
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) fn register_undelete(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<()> {
    undelete::register(state)
}

/// Host inputs shared by the R88ad Glue globals.
#[derive(Debug, Default)]
pub struct GlueHostState {
    pub server: GlueServerState,
    /// Ordered character-select group records supplied by the host.
    pub character_groups: Vec<CharacterGroupInput>,
    pub timerunning_conversion: TimerunningConversionSettings,
    #[cfg(not(feature = "client-wrath"))]
    undelete: undelete::UndeleteStatus,
    /// R88ad.8 shared minimum-expansion state. The value Lua first observes is
    /// UNKNOWN, so the empty host input is zero (the zero-filled image storage).
    pub minimum_expansion_level: u32,
    /// R88ad.9 high-resolution file IDs for which a native background object's
    /// availability helper returns nonzero. Empty: no native background objects.
    pub login_background_file_ids: BTreeSet<i32>,
    pub audio: GlueAudioState,
}

/// Server settings of `IsCharacterTimerunningConversionAllowed`. The names are INFERRED; the
/// defaults are the VERIFIED initial values (answer 285 part 3).
#[derive(Clone, Debug)]
pub struct TimerunningConversionSettings {
    pub enabled: bool,
    pub delay_seconds: i64,
    /// A negative number is no limit.
    pub max_season_id: i64,
}

impl Default for TimerunningConversionSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            delay_seconds: 0,
            max_season_id: -1,
        }
    }
}

/// Character-select group metadata read by the original list consumer.
#[derive(Clone, Debug)]
pub struct CharacterGroupInput {
    pub group_id: u32,
    pub name: String,
    pub warband_scene_id: u32,
    pub random_warband_scene_id: u32,
    pub num_char_slots: u32,
    pub char_start_index: u32,
    pub is_collapsed: bool,
}

/// R88ad.8 connection snapshot read by `GetServerName` and `IsConnectedToServer`.
#[derive(Clone, Debug, Default)]
pub struct GlueServerState {
    /// Native connection-availability flag; its writers are host transitions.
    pub available: bool,
    pub name: Option<String>,
    /// `Cfg_Configs` row hit with its first and second Booleans; `None` is a miss.
    pub config: Option<(bool, bool)>,
    /// Result of the native connection-value test, published only on a row hit.
    pub additional_connection_flag: bool,
    /// Stored realm number of a present connection object.
    pub realm_number: Option<i32>,
}

/// One stored R88ad.10 audio handle. Backend activity is a host input.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlueAudioHandle {
    pub id: u32,
    pub kit: i32,
    pub active: bool,
}

/// Audio operations submitted by the Glue audio globals, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GlueAudioRequest {
    StartMusic { kit: i32, handle: u32 },
    StopMusic { handle: u32 },
    StartAmbience { kit: i32, fade_ms: i32, handle: u32 },
    StopAmbience { handle: u32 },
}

/// R88ad.10 in-process music and ambience state.
#[derive(Debug)]
pub struct GlueAudioState {
    /// The two native control flags; both set suppresses `PlayGlueMusic`.
    pub music_suppressed: [bool; 2],
    pub music: GlueAudioHandle,
    pub other_music: GlueAudioHandle,
    pub requested_music_kit: i32,
    /// Stop markers for `music` and `other_music`.
    pub music_stop_markers: [bool; 2],
    pub ambience: GlueAudioHandle,
    pub requested_ambience_kit: i32,
    pub ambience_stop_marker: bool,
    pub requests: Vec<GlueAudioRequest>,
    /// Last issued handle ID; zero is the empty handle.
    pub next_handle: u32,
}

impl Default for GlueAudioState {
    /// Image initialization: zero kits and handles, stop markers true.
    fn default() -> Self {
        Self {
            music_suppressed: [false; 2],
            music: GlueAudioHandle::default(),
            other_music: GlueAudioHandle::default(),
            requested_music_kit: 0,
            music_stop_markers: [true; 2],
            ambience: GlueAudioHandle::default(),
            requested_ambience_kit: 0,
            ambience_stop_marker: true,
            requests: Vec::new(),
            next_handle: 0,
        }
    }
}

/// R88ad.8 native update routine: store a differing value, then notify.
pub fn update_minimum_expansion_level(env: &WowLuaEnv, level: u32) -> crate::Result<()> {
    let previous = std::mem::replace(
        &mut env.state().borrow_mut().glue_state.minimum_expansion_level,
        level,
    );
    if previous != level {
        env.fire_event("MIN_EXPANSION_LEVEL_UPDATED")?;
    }
    Ok(())
}

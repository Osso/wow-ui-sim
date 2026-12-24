//! Data-only PvP field records shared by C_PvP and PvP match queries.

use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct AreaPvpInputs {
    pub current_area_id: Option<u32>,
    pub area_flags: HashMap<u32, u32>,
}

/// Fields declared by Mists PvpInfoDocumentation's BattlefieldVehicleInfo.
#[derive(Debug, Clone)]
pub struct BattlefieldVehicle {
    pub x: f64,
    pub y: f64,
    pub name: String,
    pub is_occupied: bool,
    pub atlas: String,
    pub texture_width: f64,
    pub texture_height: f64,
    pub facing: f64,
    pub is_player: bool,
    pub is_alive: bool,
    pub should_draw_below_player_blips: bool,
}

#[derive(Debug, Default)]
pub struct OutdoorPvpWorldState {
    pub values: HashMap<i32, i64>,
}

#[derive(Debug, Clone)]
pub struct SkirmishInfo {
    pub name: String,
    pub matchmaking_type: u32,
    pub min_players: u32,
    pub max_players: u32,
    pub icon: u32,
    pub long_description: String,
    pub short_description: String,
}

#[derive(Debug, Clone)]
pub struct WarModeState {
    pub desired: bool,
    pub reward_bonus: f64,
    pub active: bool,
    pub toggle_area: bool,
}

/// Simulator-observable transport submissions, not server acceptance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PvpRequest {
    Set(bool),
    Toggle,
}

#[derive(Debug, Default)]
pub struct PvpRequestTransport {
    pub state: Option<i32>,
    pub submitted: Vec<PvpRequest>,
}

/// Supplied inputs for the battleground enlistment query.
#[derive(Debug, Default)]
pub struct BattlegroundEnlistmentInputs {
    pub player_level: Option<u32>,
    pub prerequisites_present: bool,
    pub flags_allow: bool,
    pub configuration_key: Option<u8>,
    pub cache_enabled: bool,
    pub cached_values: std::collections::HashMap<i32, i64>,
}

/// Catalog classification, independent of queue membership or active match state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainingGroundKind {
    Arena,
    Battleground,
}

#[derive(Debug, Default)]
pub struct MatchObservations {
    pub currencies: Vec<PostMatchCurrency>,
    pub items: Vec<PostMatchItem>,
    pub flags: Vec<BattlefieldFlag>,
    pub deserter_penalty: Option<RatedMatchDeserterPenalty>,
}

#[derive(Debug, Clone)]
pub struct PostMatchCurrency {
    pub currency_type: i32,
    pub quantity_changed: i64,
}

#[derive(Debug, Clone)]
pub struct PostMatchItem {
    pub kind: String,
    pub link: String,
    pub quantity: i64,
    pub spec_id: i32,
    pub sex: i32,
    pub is_upgraded: bool,
}

#[derive(Debug, Clone)]
pub struct BattlefieldFlag {
    pub texture: i64,
    pub positions: HashMap<i32, (f64, f64)>,
}

#[derive(Debug, Clone, Copy)]
pub struct RatedMatchDeserterPenalty {
    pub personal_rating_change: i32,
    pub queue_penalty_spell_id: i32,
    pub queue_penalty_duration: i32,
}

#[cfg(not(feature = "client-wrath"))]
#[derive(Debug, Clone, Copy)]
pub struct CrowdControlWindow {
    pub start_time: f64,
    pub duration: f64,
}

/// The spell that removes crowd control, and the item that casts it (0: none).
#[cfg(not(feature = "client-wrath"))]
#[derive(Debug, Clone, Copy)]
pub struct CrowdControlRemover {
    pub spell_id: i32,
    pub item_id: i32,
}

#[derive(Debug, Clone)]
pub struct ArenaOpponent {
    pub guid: String,
    pub class_index: i32,
    pub spec_id: u32,
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "client-mists"
))]
#[derive(Debug, Default, Clone, Copy)]
pub struct PvpMatchFlags {
    pub brawl: bool,
    pub solo_shuffle: bool,
    pub factional: bool,
}

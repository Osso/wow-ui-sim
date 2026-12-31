//! Small admin-facing SimState sub-structs — separated from
//! `state.rs` so the main `SimState` definition + default/new machinery
//! stays readable.
//!
//! Everything here is a data holder owned by `SimState`: the public
//! API surface for each struct is defined by `A_Admin.Set*` setters
//! and the corresponding `C_*`/global probes in `lua_api::globals`.

mod archaeology;
mod arrow_callouts;
mod binding_table;
mod chords;
mod gardenweald;
mod quest_log;
mod viewed_artifact;
mod wow_labs;

pub use archaeology::{ArchaeologyArtifact, ArchaeologyRace, ArchaeologyState, SelectedArtifact};
pub use arrow_callouts::{ArrowCalloutInfo, ArrowCalloutState};
pub(crate) use binding_table::{BindingTable, SavedSet};
pub use chords::BindingChord;
pub use gardenweald::GardenwealdState;
#[cfg(feature = "client-wrath")]
pub use quest_log::WrathQuestRow;
#[cfg(feature = "client-wrath")]
pub(crate) use quest_log::WrathRow;
pub use quest_log::{
    QuestBounty, QuestLogEntry, QuestLogState, QuestRewardCurrency, QuestRewardItem,
    QuestRewardSpell, QuestRewardValues,
};
pub use viewed_artifact::{
    ArtifactAppearanceInfo, ArtifactAppearanceSetInfo, ArtifactArtInfo, ArtifactPowerInfo,
    ColorRgb, MetaPowerEntry, RelicSlotInfo, ViewedArtifactState,
};
pub use wow_labs::{
    WowLabsAreaInfo, WowLabsCircleInfo, WowLabsDataManagerState, WowLabsMatchmakingState,
    WowLabsPartyInvite, WowLabsPartyMember, WowLabsPoint, WowLabsState,
};

use crate::c_api::c_voice_chat_devices::VoiceAudioDevice;
use std::collections::{HashMap, HashSet};

/// Supplied game-clock time, or unknown when no time source is available.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameClock {
    pub time: Option<(u8, u8)>,
}

impl Default for GameClock {
    fn default() -> Self {
        Self {
            time: Some((12, 0)),
        }
    }
}

/// Simulated network statistics returned by `GetNetStats()`.
///
/// WoW's real `GetNetStats` returns `(bandwidthIn, bandwidthOut, latencyHome,
/// latencyWorld)` in (kB/s, kB/s, ms, ms). The sim has no socket, so these are
/// purely a state knob — tests set values via the admin API to drive UI code
/// that renders latency/bandwidth indicators.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct NetStats {
    pub bandwidth_in_kbps: f64,
    pub bandwidth_out_kbps: f64,
    pub latency_home_ms: f64,
    pub latency_world_ms: f64,
}

/// Modifier-key down state. `IsModifierKeyDown()` returns true iff any of
/// shift/control/alt is held — matches real WoW's inclusive-or semantic,
/// excluding the meta key (meta tests via the dedicated `IsMetaKeyDown`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ModifierKeys {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
    pub meta: bool,
}

impl ModifierKeys {
    /// True iff shift, control, or alt is currently down. Does not include
    /// meta — WoW keeps that on its own `IsMetaKeyDown()` probe.
    pub fn any_modifier(&self) -> bool {
        self.shift || self.control || self.alt
    }
}

/// Mouse-button state, with the down state backing `IsMouseButtonDown([button])`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MouseButtons {
    pub left: bool,
    pub right: bool,
    pub middle: bool,
    pub button4: bool,
    pub button5: bool,
    /// Current click-script button number, independent of physical down state.
    pub script_button: Option<u8>,
    /// Whether a script or a binding of a key or a mouse button runs. `Button:Click()` does not
    /// start it. It permits a UI reload by add-on code.
    pub input_scope: bool,
}

impl MouseButtons {
    pub fn any_down(&self) -> bool {
        self.left || self.right || self.middle || self.button4 || self.button5
    }

    pub fn is_down(&self, button: Option<&str>) -> bool {
        let Some(button) = button else {
            return self.any_down();
        };
        match button.to_ascii_lowercase().as_str() {
            "leftbutton" | "left" => self.left,
            "rightbutton" | "right" => self.right,
            "middlebutton" | "middle" => self.middle,
            "button4" => self.button4,
            "button5" => self.button5,
            _ => false,
        }
    }

    pub fn set_down(&mut self, button: &str, down: bool) -> bool {
        match button.to_ascii_lowercase().as_str() {
            "leftbutton" | "left" => self.left = down,
            "rightbutton" | "right" => self.right = down,
            "middlebutton" | "middle" => self.middle = down,
            "button4" => self.button4 = down,
            "button5" => self.button5 = down,
            _ => return false,
        }
        true
    }
}

/// Pet-battle state backing `C_PetBattles.GetNumPets(owner)` /
/// `GetBattleState()`. WoW's `owner` argument is 1 (player) or 2 (enemy);
/// other values return 0. `battle_state` mirrors
/// `Enum.PetbattleState` — default 0 (`PVEInvitationSent` / "no active
/// battle"). Non-zero = some battle phase is active.
///
/// Extended fields back the full 15-method C_PetBattles surface: per-side
/// active-pet index, per-pet stat records, round timing, turn result, and
/// PvP matchmaking flag.
#[derive(Debug, Clone, PartialEq)]
pub struct PetBattleState {
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    pub runtime: crate::c_api::pet_battle_runtime_model::PetBattleRuntime,
    pub num_pets_player: i32,
    pub num_pets_enemy: i32,
    pub battle_state: i32,
    /// 1-based active pet slot for the player side.
    pub active_pet_player: i32,
    /// 1-based active pet slot for the enemy side.
    pub active_pet_enemy: i32,
    /// Pets on the player's side (up to 3).
    pub player_pets: Vec<PetBattlePet>,
    /// Pets on the enemy's side (up to 3).
    pub enemy_pets: Vec<PetBattlePet>,
    /// Milliseconds left in the current round (0 = no round active).
    pub round_time_left_ms: f64,
    /// Total duration of a round in milliseconds.
    pub round_time_ms: f64,
    /// Last-turn result code (0 = not set / in-progress).
    pub turn_result: i32,
    /// Supplied legality for switching into each of the three player pet slots.
    pub can_swap_in: [bool; 3],
    /// Supplied legality for switching out the active player pet.
    pub can_active_pet_swap_out: bool,
    /// Supplied availability of the skip action for the current turn.
    pub skip_available: bool,
    /// Whether StartPVPMatchmaking has been called without a cancellation.
    pub is_matchmaking: bool,
}

// INFERRED legacy sample inputs are retained outside the approved migration profiles.
const LEGACY_PET_SAMPLES: bool = !cfg!(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever"
));

fn initial_pet_roster(make: fn() -> PetBattlePet) -> Vec<PetBattlePet> {
    LEGACY_PET_SAMPLES.then(make).into_iter().collect()
}

impl Default for PetBattleState {
    fn default() -> Self {
        Self {
            #[cfg(any(
                feature = "client-retail",
                feature = "client-ptr",
                feature = "client-wowforever"
            ))]
            runtime: Default::default(),
            num_pets_player: i32::from(LEGACY_PET_SAMPLES),
            num_pets_enemy: i32::from(LEGACY_PET_SAMPLES),
            battle_state: 0,
            active_pet_player: 1,
            active_pet_enemy: 1,
            player_pets: initial_pet_roster(PetBattlePet::default_player),
            enemy_pets: initial_pet_roster(PetBattlePet::default_enemy),
            round_time_left_ms: 0.0,
            round_time_ms: 30_000.0,
            turn_result: 0,
            can_swap_in: [false; 3],
            can_active_pet_swap_out: false,
            skip_available: false,
            is_matchmaking: false,
        }
    }
}

/// Stats and ability list for a single pet in a pet battle.
#[derive(Debug, Clone, PartialEq)]
pub struct PetBattlePet {
    pub name: String,
    /// Supplied model/skin identity; None means unknown simulator input.
    pub display_id: Option<i32>,
    pub species_id: i32,
    pub level: i32,
    pub max_health: i32,
    pub current_health: i32,
    pub power: i32,
    pub speed: i32,
    /// Enum.BattlePetType — 1 = Humanoid, 2 = Dragonkin, …
    pub pet_type: i32,
    /// Ability IDs available to this pet (up to 6).
    pub ability_ids: Vec<i32>,
    /// Current XP for this pet.
    pub xp: i32,
    /// Max XP until next level.
    pub max_xp: i32,
}

impl PetBattlePet {
    pub fn default_player() -> Self {
        Self {
            name: "Squirrel".into(),
            display_id: None,
            species_id: 39,
            level: 1,
            max_health: 289,
            current_health: 289,
            power: 10,
            speed: 20,
            pet_type: 1,
            ability_ids: vec![110, 111, 112],
            xp: 0,
            max_xp: 100,
        }
    }

    pub fn default_enemy() -> Self {
        Self {
            name: "Rabbit".into(),
            display_id: None,
            species_id: 87,
            level: 1,
            max_health: 305,
            current_health: 305,
            power: 9,
            speed: 22,
            pet_type: 1,
            ability_ids: vec![120, 121, 122],
            xp: 0,
            max_xp: 100,
        }
    }
}

/// Hunter / warlock pet state — drives the four legacy pet-stat
/// probes (`GetPetExperience` / `GetPetHappiness` / `GetPetLoyalty` /
/// `GetPetTimeInCombat`).
///
/// Modern WoW no longer exposes happiness / loyalty for hunter pets
/// (they were removed in Cataclysm), so the sim defaults all four
/// fields to 0 / empty. Addons that still query these probes receive
/// retail's modern shape unless a test seeds the struct.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PetOrder {
    Attack(String),
    Follow,
    Stay,
}

/// Level, health and power of the pet.
#[derive(Debug, Default, Clone)]
pub struct PetVitals {
    pub level: i32,
    pub health: i32,
    pub health_max: i32,
    pub power: i32,
    pub power_max: i32,
    pub power_type: i32,
}

/// One row of the pet spellbook. The host supplies the whole row, because the
/// spell data of the simulator has no pet ability rows for each client.
#[derive(Debug, Default, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PetSpell {
    pub spell_id: u32,
    pub name: String,
    #[serde(default)]
    pub subtext: String,
    /// File data ID.
    pub icon: u32,
    #[serde(default)]
    pub passive: bool,
}

/// The one summoned combat pet of the player. It is present when `icon` is set.
#[derive(Debug, Default, Clone)]
pub struct PetState {
    /// The pet spellbook in book order, passive spells included.
    pub spells: Vec<PetSpell>,
    /// `None`: the unit "pet" shows the level, health and power of the player.
    pub vitals: Option<PetVitals>,
    /// Current commanded activity, including the resolved attack target GUID.
    pub order: Option<PetOrder>,
    /// Independent host-supplied capabilities of the summoned combat pet.
    pub can_abandon: bool,
    /// A pet can get a new name only once (Wrath `NEWBIE_TOOLTIP_UNIT_PET_RENAME`).
    pub can_rename: bool,
    /// One-based index of the learned Mists specialization of this pet.
    #[cfg(feature = "client-mists")]
    pub specialization: Option<u32>,
    /// Name that the player gave. `None`: the unit "pet" shows the player name.
    pub name: Option<String>,
    pub dismissal_restricted: bool,
    /// Local dismissal request; no server acknowledgement is implied.
    pub dismiss_requested: bool,
    /// Move-to command waiting for a ground click, independent of spell targeting.
    pub move_to_pending: bool,
    /// Screen press begun while that move-to confirmation was pending.
    pub move_to_screen_click_started: bool,
    /// Supplied pet bar reaction cache and native control mask.
    pub reaction: u8,
    pub control_mask: u32,
    /// Independent summoned-pet melee haste percentage; None means no stat input.
    #[cfg(feature = "explicit-stat-inputs")]
    pub melee_haste_pct: Option<f64>,
    /// Independent summoned-pet spell bonus damage; None means no stat input.
    pub spell_bonus_damage: Option<f64>,
    /// Host-supplied summoned-pet percentages; zero is the scenario default.
    #[cfg(modern_retail_api)]
    pub combat_stats: super::globals::real::pet_stats::PetCombatStats,
    /// Current summoned pet portrait texture. Drives `GetPetIcon`; `None`
    /// represents no summoned pet.
    pub icon: Option<String>,
    /// Supplied battle-pet GUID for `C_PetJournal.IsCurrentlySummoned`.
    pub summoned_battle_pet_guid: Option<String>,
    /// Supplied CreatureFamily ID of the summoned pet; the simulator has no
    /// creature model to resolve it. Drives `C_PetInfo.GetPetTalentTree`.
    pub creature_family_id: Option<u32>,
    /// Supplied `UnitSex` value of the summoned pet (3 is female); zero is
    /// unknown. Drives `C_PetInfo.GetPetTalentTree`.
    pub sex: i32,
    /// Current XP within the pet's level. Drives `GetPetExperience`
    /// (first return).
    pub xp: i32,
    /// XP required for the pet to ding. Drives `GetPetExperience`
    /// (second return).
    pub xp_max: i32,
    /// Classic-era happiness level (1 = Unhappy, 2 = Content,
    /// 3 = Happy). Drives `GetPetHappiness` (first return). 0 = no pet.
    pub happiness: i32,
    /// Classic-era damage percentage (75/100/125 depending on
    /// happiness). Drives `GetPetHappiness` (second return).
    pub damage_percent: i32,
    /// Classic-era loyalty gain rate (internal counter). Drives
    /// `GetPetHappiness` (third return).
    pub loyalty_rate: i32,
    /// Classic-era loyalty level as a localized string (e.g.
    /// `"Loyal"`). Drives `GetPetLoyalty`. Empty when no pet.
    pub loyalty_label: String,
    /// Supplied Forever summoned-pet diet, training and presentation inputs.
    #[cfg(modern_retail_api)]
    pub forever: crate::c_api::c_pet_forever::PetPresentation,
    /// Seconds the pet has been in combat. Drives `GetPetTimeInCombat`.
    pub time_in_combat: i32,
}

impl PetState {
    pub fn is_present(&self) -> bool {
        self.icon.is_some()
    }

    pub fn spell(&self, spell_id: u32) -> Option<&PetSpell> {
        self.spells.iter().find(|spell| spell.spell_id == spell_id)
    }
}

/// A single chat / addon message entry in the simulator's outbound log.
/// `kind` is `"chat"` for `SendChatMessage` or `"addon"` for
/// `SendAddonMessage`.
#[derive(Debug, Clone)]
pub struct MessageLogEntry {
    pub kind: String,
    pub prefix: String,
    pub message: String,
    pub channel: String,
    pub target: String,
}

/// A member inside a simulated voice-chat channel.
#[derive(Debug, Clone)]
pub struct VoiceMember {
    pub member_id: i32,
    pub name: String,
    pub is_active_speaker: bool,
    pub volume: f64,
}

/// A simulated voice-chat channel with its member list.
#[derive(Debug, Clone)]
pub struct VoiceChannel {
    pub channel_id: i32,
    pub name: String,
    pub channel_type: i32,
    pub members: Vec<VoiceMember>,
}

/// Voice chat presentation state: volume sliders + mute/deafen flags.
/// Volumes are `[0.0, 1.0]`. `headset_mode` reflects whether the
/// headset-check confirmation dialog has been accepted.
#[derive(Debug, Clone)]
pub struct VoiceChatState {
    /// Supplied voice-service login state; independent of connection and readiness.
    /// INFERRED R88eb: no initial voice login session.
    pub logged_in: bool,
    /// Host-supplied settings-access observation; None is unknown, not denied.
    pub can_access_settings: Option<bool>,
    /// Supplied device catalogs; None answers the documented nil result.
    /// Initial system default is inferred (docs/specs/voice-audio-devices.md).
    pub input_devices: Option<Vec<VoiceAudioDevice>>,
    pub output_devices: Option<Vec<VoiceAudioDevice>>,
    pub microphone_volume: f32,
    pub output_volume: f32,
    pub muted: bool,
    pub deafened: bool,
    pub headset_mode: bool,
    /// Whether voice chat is enabled in settings. Drives `IsVoiceEnabled`.
    /// Forever's offline scenario disables this service until explicitly supplied.
    pub enabled: bool,
    /// Whether the player is actively using voice chat (connected and
    /// in a channel). Drives `IsUsingVoiceChat`. Default false.
    pub using: bool,
    /// Whether the voice-chat client is currently establishing a
    /// connection. Drives `VoiceChat_IsConnecting`.
    pub connecting: bool,
    /// Supplied voice service connection state.
    pub connection_ready: bool,
    /// Whether the local player is currently transmitting voice.
    /// Drives `VoiceChat_IsTalking`.
    pub talking: bool,
    /// Explicit global transcription activity; false default is simulator policy.
    /// Independent of permission and per-channel snapshots, not native aggregation.
    pub is_transcribing: bool,
    /// Explicit Speak For Me activity; false default is simulator policy.
    /// Independent of transcription, permission and channel state.
    pub is_speak_for_me_active: bool,
    /// Permission for Speak For Me. VERIFIED (clean-room answer 508): the locale decides, not
    /// the voice login; enUS has it.
    pub is_speak_for_me_allowed: bool,
    /// Supplied push-to-talk button; `None` while it does not matter (INFERRED).
    pub push_to_talk_pressed: Option<bool>,
    /// Simulated channel list. Drives `GetChannels`, `GetChannel`, etc.
    pub channels: Vec<VoiceChannel>,
    /// ID of the currently active channel, or None. Drives `GetActiveChannelID`.
    pub active_channel_id: Option<i32>,
    /// Connection status code (0=Disconnected, 1=Connecting, 2=Connected).
    /// Drives `GetCurrentVoiceChatConnectionStatusCode`.
    pub connection_status: i32,
    /// Master volume scale `[0.0, 1.0]`. Drives `GetMasterVolumeScale`.
    pub master_volume_scale: f64,
    /// Whether parental controls have disabled voice chat.
    /// Drives `IsParentalDisabled`.
    pub is_parental_disabled: bool,
    /// INFERRED R88fv (native evidence pending): supplied permission for voice-chat UI access.
    pub can_use_voice_chat: bool,
    /// INFERRED R88fv (native evidence pending): supplied per-club join error reasons.
    pub join_club_voice_channel_errors: HashMap<String, i32>,
    /// INFERRED R88fv (native evidence pending): community voice joins in progress.
    pub pending_channel_joins: HashSet<(i32, Option<String>, Option<String>)>,
    /// Supplied remote (Speak For Me) TTS voices as `(voiceID, name)`.
    /// INFERRED R88g9 (native evidence pending): empty until supplied.
    pub remote_tts_voices: Vec<(i32, String)>,
    /// Local host TTS voice catalogue; empty until explicitly supplied.
    pub local_tts_voices: Vec<(i32, String)>,
    /// Host voice capture, key binding and channel discovery state.
    pub forever_session: crate::c_api::VoiceSession,
}

impl Default for VoiceChatState {
    fn default() -> Self {
        Self {
            logged_in: false,
            can_access_settings: initial_voice_settings_access(),
            input_devices: Some(vec![VoiceAudioDevice::system_default()]),
            output_devices: Some(vec![VoiceAudioDevice::system_default()]),
            microphone_volume: 1.0,
            output_volume: 1.0,
            muted: false,
            deafened: false,
            headset_mode: false,
            enabled: !cfg!(feature = "client-wowforever"),
            using: false,
            connecting: false,
            connection_ready: false,
            talking: false,
            is_transcribing: false,
            is_speak_for_me_active: false,
            is_speak_for_me_allowed: true,
            push_to_talk_pressed: None,
            channels: seeded_voice_channels(),
            active_channel_id: None,
            connection_status: 2,
            master_volume_scale: 1.0,
            is_parental_disabled: false,
            can_use_voice_chat: true,
            join_club_voice_channel_errors: HashMap::new(),
            pending_channel_joins: HashSet::new(),
            remote_tts_voices: Vec::new(),
            local_tts_voices: Vec::new(),
            forever_session: Default::default(),
        }
    }
}

/// Native evidence (PTR 12.1.7, Retail 12.1.5, Forever 1.60.1): settings access
/// requires voice-service readiness. Mists/Era/Anniversary share the Audio.lua
/// polling loop but have no binary evidence.
fn initial_voice_settings_access() -> Option<bool> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    match ACTIVE {
        ClientProfile::Wrath => None,
        _ => Some(false),
    }
}

fn seeded_voice_channels() -> Vec<VoiceChannel> {
    vec![VoiceChannel {
        channel_id: 1,
        name: "Party".to_string(),
        channel_type: 1,
        members: seeded_voice_members(),
    }]
}

fn seeded_voice_members() -> Vec<VoiceMember> {
    vec![
        VoiceMember {
            member_id: 1,
            name: "Player1".to_string(),
            is_active_speaker: true,
            volume: 1.0,
        },
        VoiceMember {
            member_id: 2,
            name: "Player2".to_string(),
            is_active_speaker: false,
            volume: 0.8,
        },
    ]
}

/// Single gossip option row matching `C_GossipInfo.GossipOptionUIInfo`.
/// `rewards` (Retail, PTR, Forever) is omitted: always an empty array in the sim.
#[derive(Debug, Default, Clone)]
pub struct GossipOption {
    pub gossip_option_id: u32,
    pub order_index: u32,
    pub name: String,
    pub flags: u32,
    pub icon: u32,
    pub spell_id: Option<u32>,
    pub select_option_when_only_option: bool,
    /// `Enum.GossipOptionStatus`; 0 is `Available`.
    pub status: u32,
    pub override_icon_id: Option<u32>,
    pub failure_description: Option<String>,
}

/// Single quest row used by both `GetActiveQuests` and `GetAvailableQuests`.
/// Matches `C_GossipInfo.GossipQuestUIInfo`.
#[derive(Debug, Default, Clone)]
pub struct GossipQuestRow {
    pub quest_id: u32,
    pub quest_info_id: u32,
    pub quest_level: i32,
    pub title: String,
    pub is_important: bool,
    pub is_legendary: bool,
    pub is_meta: bool,
    pub is_trivial: bool,
    pub is_ignored: bool,
    pub frequency: Option<i32>,
    pub is_complete: Option<bool>,
    pub repeatable: Option<bool>,
}

/// Active gossip-dialog state. Retail fires `GOSSIP_SHOW` when a
/// gossip window opens against an NPC and `GOSSIP_CLOSED` when the
/// player walks away. The sim exposes three count knobs that probes
/// return + an `active` flag so listeners know whether a dialog is
/// up (the `open` half of the event pair).
#[derive(Debug, Default, Clone)]
pub struct GossipState {
    pub active: bool,
    /// Stored quest-dialog giver identity; zero suppresses local quest closure.
    pub giver_guid: u64,
    /// Supplied Wrath quest notification identity, independent of the NPC GUID.
    #[cfg(feature = "client-wrath")]
    pub inform_guid: u64,
    /// Supplied Wrath quest interaction identity; not the soft-target selection.
    #[cfg(feature = "client-wrath")]
    pub interact_guid: u64,
    pub text: String,
    pub num_options: i32,
    pub num_available_quests: i32,
    pub num_active_quests: i32,
    pub options: Vec<GossipOption>,
    pub active_quests: Vec<GossipQuestRow>,
    pub available_quests: Vec<GossipQuestRow>,
    pub presentation: crate::c_api::c_gossip_dialog::GossipPresentation,
    pub option_actions: crate::c_api::c_gossip_dialog::GossipOptionActions,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub pois: HashMap<i32, GossipPoiInfo>,
    /// The quest of a `DeclineQuest` request that waits for the server answer.
    #[cfg(not(feature = "client-wrath"))]
    pub pending_decline: Option<i32>,
}

impl GossipState {
    /// Ends the NPC interaction: no `questnpc` and no gossip or quest rows.
    pub(crate) fn end_npc(&mut self) {
        self.active = false;
        self.presentation = Default::default();
        self.option_actions.reset_dialog();
        self.text.clear();
        self.options.clear();
        self.active_quests.clear();
        self.available_quests.clear();
        self.num_options = 0;
        self.num_active_quests = 0;
        self.num_available_quests = 0;
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[derive(Debug, Clone)]
pub struct GossipPoiInfo {
    pub poi_id: i32,
    pub name: String,
    pub position: (f64, f64),
    pub atlas_name: Option<String>,
    pub texture_index: i32,
    /// Optional explicit battle-map flag (admin argument 8). Absent
    /// means the base admin default `false` (INFERRED); `push_poi_info`
    /// always publishes a boolean.
    pub in_battle_map: Option<bool>,
}

/// Torghast (Jailer's Tower) run state.  Drives
/// `IsOnGroundFloorInJailersTower()` — returns true when `active` and
/// `floor == 1`.  Both default to false/0 (no active run).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TorghastState {
    pub active: bool,
    pub floor: i32,
    /// Layers 4 to 6 wait for their opening date.
    pub second_row_locked: bool,
    /// Layers 7 and above wait for their opening date.
    pub third_row_locked: bool,
}

/// Single reputation-tab row. Drives the classic `GetFactionInfoByID(id)` and the
/// broader reputation window. `standing` is the 1-8 reputation tier
/// (1 Hated .. 8 Exalted). `bottom` / `top` bracket the current
/// standing's value range; `earned` is how far through that bracket
/// the player is. `at_war` / `is_watched` / `is_header` /
/// `is_collapsed` carry the flag bits that addons destructure.
#[derive(Debug, Default, Clone)]
pub struct FactionEntry {
    pub faction_id: u32,
    pub name: String,
    pub description: String,
    pub standing: i32,
    pub bottom: i64,
    pub top: i64,
    pub earned: i64,
    pub at_war: bool,
    pub can_toggle_at_war: bool,
    pub is_header: bool,
    pub is_collapsed: bool,
    pub has_rep: bool,
    pub is_watched: bool,
    pub is_child: bool,
    pub has_bonus_rep_gain: bool,
    pub can_be_lfg_bonus: bool,
}

/// Party loot-method state — drives `GetLootMethod()` and
/// `GetMasterLooterThreshold()` (and Wrath's `GetLootThreshold()`).
/// `method` is the retail token
/// (`"group"`, `"master"`, `"freeforall"`, `"roundrobin"`,
/// `"needbeforegreed"`, `"personalloot"`). `party_master_index` /
/// `raid_master_index` are 1-based loot-candidate indices that matter
/// only when `method == "master"`; 0 means "no master assigned".
/// `threshold` is the master-loot item-quality threshold: 0 Poor ..
/// 4 Epic.
#[derive(Debug, Clone)]
pub struct LootMethodState {
    pub method: String,
    pub party_master_index: i32,
    pub raid_master_index: i32,
    pub threshold: i32,
    /// Explicit loot opt-out selection; unsupplied means not opted out.
    pub opt_out: bool,
}

impl Default for LootMethodState {
    fn default() -> Self {
        Self {
            // Approved Wrath simulator default; see wrath-initial-loot spec.
            // VERIFIED (R88h166): the solo getter stages Group on Forever
            // and Personal on Retail. Group formation policy is UNKNOWN.
            method: match crate::client_profile::ACTIVE {
                crate::client_profile::ClientProfile::Wrath => "freeforall",
                crate::client_profile::ClientProfile::WowForever => "group",
                // INFERRED: the classic unit menus offer no personal loot.
                client if client.is_classic() => "group",
                _ => "personalloot",
            }
            .into(),
            party_master_index: 0,
            raid_master_index: 0,
            // Wrath: approved temporary Uncommon fixture, not native parity.
            // Retire this fixture when native group loot threshold state is modeled.
            threshold: 2,
            opt_out: false,
        }
    }
}

/// Active trade window state. `None` means no trade in progress.
#[derive(Debug, Default, Clone)]
pub struct TradeState {
    /// Owned bag payloads reserved until the trade settles or rolls back.
    pub bag_offers: [Option<TradeBagOffer>; 7],
    /// Opponent's display name.
    pub target: String,
    /// Opponent's identity when a unit resolved at trade start.
    pub target_guid: Option<String>,
    /// Item ids in the 7 player trade slots (retail has 7 including the
    /// non-tradable slot). `0` means empty.
    pub player_slots: [u32; 7],
    /// Item ids in the 7 opponent trade slots.
    pub target_slots: [u32; 7],
    /// Copper offered by the player.
    pub player_money: u64,
    /// Part of the offer already removed from the wallet by cursor deposits.
    pub deposited_money: u64,
    /// Copper offered by the opponent.
    pub target_money: u64,
    /// Whether the player has pressed Accept.
    pub player_accepted: bool,
    /// Whether the opponent has pressed Accept.
    pub target_accepted: bool,
}

#[derive(Debug, Clone)]
pub struct TradeBagOffer {
    pub source: (i32, i32),
    pub item: sim_inventory::BagItem,
}

/// A chat window's presentation + subscription state. Keyed by the
/// window's 1-based chat-frame index (e.g. ChatFrame1 → index 1).
/// Drives the `SetChatWindow*` / `AddChatWindowChannel` /
/// `GetChatWindow*` verb family.
#[derive(Debug, Clone)]
pub struct ChatWindow {
    pub name: String,
    pub font_size: f32,
    pub alpha: f32,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub shown: bool,
    pub locked: bool,
    /// INFERRED R88g4 (native evidence pending): FrameXML passes this index to `FCF_DockFrame`.
    pub docked_index: Option<i32>,
    pub uninteractable: bool,
    pub saved_width: Option<f32>,
    pub saved_height: Option<f32>,
    pub saved_point: Option<String>,
    pub saved_x_offset: Option<f32>,
    pub saved_y_offset: Option<f32>,
    /// Channels subscribed to this window, in insertion order.
    pub channels: Vec<String>,
    /// Channel membership mirror for idempotent insertion without scanning.
    pub channel_names: HashSet<String>,
    /// Message-type names this window receives (e.g. `"SAY"`, `"YELL"`).
    pub messages: Vec<String>,
}

impl ChatWindow {
    /// INFERRED R88g4 (native evidence pending): first-login General and Combat Log windows are shown and docked.
    pub fn for_index(index: i32) -> Self {
        Self {
            shown: (1..=2).contains(&index),
            docked_index: (1..=2).contains(&index).then_some(index),
            alpha: 0.25,
            r: 0.0,
            g: 0.0,
            b: 0.0,
            ..Self::default()
        }
    }
}

impl Default for ChatWindow {
    fn default() -> Self {
        Self {
            name: String::new(),
            font_size: 12.0,
            alpha: 1.0,
            r: 1.0,
            g: 1.0,
            b: 1.0,
            shown: false,
            locked: false,
            docked_index: None,
            uninteractable: false,
            saved_width: None,
            saved_height: None,
            saved_point: None,
            saved_x_offset: None,
            saved_y_offset: None,
            channels: Vec::new(),
            channel_names: HashSet::new(),
            messages: Vec::new(),
        }
    }
}

/// A joined chat channel with its membership, moderators, and ban list.
/// Matches the shape retail addons expect when iterating the player's
/// channel list.
#[derive(Debug, Default, Clone)]
pub struct ChatChannel {
    /// Display name (e.g. `"General"`, `"Trade"`, a custom name).
    pub name: String,
    /// Channel members by display name. The local player is implicit.
    pub members: ::std::collections::BTreeSet<String>,
    /// Names granted moderator status in this channel.
    pub moderators: ::std::collections::BTreeSet<String>,
    /// Names banned from this channel — banning also removes membership.
    pub banned: ::std::collections::BTreeSet<String>,
    /// The selected owner of a locally created custom channel.
    pub owner: Option<String>,
    pub announcements: bool,
    /// Optional host-supplied `Enum.ChatChannelType` for a group display row.
    pub display_group_type: Option<i32>,
    /// R88h137: the joined triple is disabled only when this state equals 1.
    pub joined_state: i32,
    /// Explicit display-count observation: Some(None) is nil, Some(Some(0)) is zero.
    pub display_count_override: Option<Option<u32>>,
    /// Full-width member-count observation; separate from the display-row count.
    pub roster_count_override: Option<u64>,
    /// Host-supplied aliases for the native name lookup.
    pub name_aliases: Vec<String>,
}

/// Battlefield / arena / LFG queue state. A single slot models the
/// active queue — retail supports multiple concurrent slots, the sim
/// does not need them yet. `index` is the 1-based slot id callers
/// reference (e.g. `GetBattlefieldStatus(i)`); `name` is the
/// human-readable queue name for display.
#[derive(Debug, Default, Clone)]
pub struct BattlefieldQueue {
    pub status: BattlefieldStatus,
    pub index: i32,
    pub name: String,
    /// End of the offer to enter in state `Confirm`, end of the match in state `Active`.
    pub expiration_deadline: Option<std::time::Duration>,
    pub assigned_spec: Option<i32>,
    pub queued_at: Option<std::time::Duration>,
    pub estimated_wait_ms: u32,
    pub suspended: bool,
    /// The battleground instance that the player selected; 0 is the first available one.
    pub instance_id: i32,
    /// None for an unrated queue.
    pub rated: Option<RatedQueue>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RatedQueue {
    Battleground,
    Arena {
        team_size: i32,
    },
    /// Six players queue alone.
    #[cfg(modern_retail_api)]
    SoloShuffle,
}

impl RatedQueue {
    /// Zero for a battleground: the minimap menu shows each other size as an arena.
    pub(crate) fn arena_team_size(self) -> i32 {
        match self {
            Self::Battleground => 0,
            Self::Arena { team_size } => team_size,
            #[cfg(modern_retail_api)]
            Self::SoloShuffle => 3,
        }
    }
}

impl BattlefieldQueue {
    pub(crate) fn time_to_expiration(&self, now: std::time::Duration) -> std::time::Duration {
        self.expiration_deadline
            .map_or(std::time::Duration::ZERO, |deadline| {
                deadline.saturating_sub(now)
            })
    }

    pub(crate) fn port_has_expired(&self, now: std::time::Duration) -> bool {
        self.expiration_deadline
            .is_some_and(|deadline| deadline <= now)
    }
}

/// The battleground that a battlemaster offers in the stock battleground window of
/// Classic. The host supplies it; without it the window lists no instance. On Wrath,
/// `RequestBattlegroundInstanceInfo` selects the battleground.
#[derive(Debug, Default, Clone)]
pub struct BattlemasterOffer {
    /// Row of `PvpCatalog::battlegrounds`, from zero.
    pub battleground_row: Option<usize>,
    pub instance_ids: Vec<i32>,
    pub can_join_as_group: bool,
    /// Selected line of the window, from zero. Line 0 is "First Available".
    pub selected_line: usize,
}

impl BattlemasterOffer {
    /// Instance of a window line, from zero; 0 for "First Available".
    pub(crate) fn instance_on_line(&self, line: usize) -> i32 {
        line.checked_sub(1)
            .and_then(|row| self.instance_ids.get(row).copied())
            .unwrap_or(0)
    }
}

/// Battlefield-queue status machine. Mirrors retail's
/// `GetBattlefieldStatus(index)` return strings — callers compare to
/// `"none" / "queued" / "confirm" / "active"`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum BattlefieldStatus {
    #[default]
    None,
    Queued,
    Confirm,
    Active,
}

impl BattlefieldStatus {
    /// Canonical WoW status string returned by `GetBattlefieldStatus`.
    pub fn as_wow_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Queued => "queued",
            Self::Confirm => "confirm",
            Self::Active => "active",
        }
    }
}

/// LFG-list counts backing `C_LFGList.GetNumApplications()` and
/// `GetNumApplicants()`. Each returns `(total, viewed)` — shape matters
/// because callers destructure both values in one statement.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct LfgListCounts {
    pub applications_total: i32,
    pub applications_viewed: i32,
    pub applicants_total: i32,
    pub applicants_viewed: i32,
}

/// A row of the binding list.
#[derive(Debug, Clone)]
pub struct BindingRow {
    pub command: String,
    pub category: String,
}

/// A binding body and its original XML source location.
#[derive(Debug, Clone)]
pub struct BindingBody {
    pub function: rilua::Val,
    pub run_on_up: bool,
}

/// The target of a `CLICK <button>:<mouseButton>` binding action.
#[derive(Debug, Clone)]
pub struct ClickBinding {
    pub button_name: String,
    pub mouse_button: String,
}

impl ClickBinding {
    pub(crate) fn action_text(button_name: &str, mouse_button: &str) -> String {
        format!("CLICK {button_name}:{mouse_button}")
    }

    /// Button names cannot contain `:` (`RestrictedFrames.lua:553`).
    pub(crate) fn parse(action: &str) -> Option<Self> {
        let (button_name, mouse_button) = action.strip_prefix("CLICK ")?.split_once(':')?;
        Some(Self {
            button_name: button_name.to_string(),
            mouse_button: mouse_button.to_string(),
        })
    }
}

/// What the release of a held binding key still has to do.
#[derive(Debug, Clone)]
pub enum PendingRelease {
    /// The binding handler took the press; the release looks the chord up again.
    Binding(BindingChord),
    /// The keyboard frame that took the key down: it gets `OnKeyUp` and no
    /// binding runs.
    Frame(u64),
    /// As `Frame`, but `OnKeyUp` runs only while the EditBox is visible and
    /// focused.
    EditBox(u64),
}

/// One binding of `SetOverrideBinding`.
#[derive(Debug, Clone)]
pub struct OverrideBinding {
    /// Frame that set it; `None` for a call without an owner frame.
    pub owner: Option<u64>,
    pub is_priority: bool,
    pub key: String,
    pub action: String,
}

/// Keybinding assignments and loaded XML binding bodies.
#[derive(Debug, Default, Clone)]
pub struct Keybindings {
    pub bodies: std::collections::HashMap<String, BindingBody>,
    /// Names of all declared commands, with or without a body or a row.
    pub commands: std::collections::HashSet<String>,
    /// Commands and headers of the loaded XML files, in XML order.
    pub declared_rows: Vec<BindingRow>,
    /// `(key, command)` of the XML `default` attributes that the default table has.
    pub declared_defaults: Vec<(String, String)>,
    pub pending_releases: std::collections::HashMap<String, PendingRelease>,
    /// Explicit active context IDs; no binding priority or routing is inferred.
    pub active_contexts: std::collections::HashSet<i32>,
    /// The active normal bindings.
    pub(crate) table: BindingTable,
    /// The saved set of the account.
    committed: SavedSet,
    /// Saved set of the character. While it exists, it is the current set.
    #[cfg(feature = "client-wrath")]
    character: Option<SavedSet>,
    /// Override bindings, oldest first; each owner has at most one per key.
    pub overrides: Vec<OverrideBinding>,
    /// `SetMouselookOverrideBinding`: the command of a key while mouse look is active.
    pub mouselook_overrides: std::collections::BTreeMap<String, String>,
}

impl Keybindings {
    /// The first two keys of the normal bindings of `action`. No override key is
    /// reported, and a key that an override masks stays (VERIFIED, request 185).
    pub fn keys_for_action(&self, action: &str) -> (Option<String>, Option<String>) {
        let mut found = self
            .bindings()
            .filter(|(_, bound)| *bound == action)
            .map(|(key, _)| key.to_string());
        (found.next(), found.next())
    }

    /// Return the action that `key` runs, preferring an override. Empty
    /// string when unbound or when the command is not declared.
    pub fn action_for_key(&self, key: &str) -> String {
        match self.override_for_key(key) {
            Some(entry) if !self.is_command(&entry.action) => String::new(),
            Some(entry) => entry.action.clone(),
            None => self.normal_action_for_key(key),
        }
    }

    /// The binding of `key` without overrides. Empty string when unbound —
    /// WoW returns `""` (not nil) for `GetBindingAction`.
    pub fn normal_action_for_key(&self, key: &str) -> String {
        self.bindings()
            .find(|(k, _)| *k == key)
            .filter(|(_, command)| self.is_command(command))
            .map(|(_, a)| a.to_string())
            .unwrap_or_default()
    }

    /// The override that wins for `key`: a priority override before a normal
    /// one, then the last one set.
    fn override_for_key(&self, key: &str) -> Option<&OverrideBinding> {
        self.overrides
            .iter()
            .filter(|entry| entry.key == key)
            .max_by_key(|entry| entry.is_priority)
    }

    pub fn shadows_default_key(&self, key: &str) -> bool {
        self.table.unbound.contains(key) || self.table.base.iter().any(|(bound, _)| bound == key)
    }

    /// Replace the override of this owner and key; an empty action removes it.
    pub fn set_override(&mut self, binding: OverrideBinding) {
        self.overrides
            .retain(|entry| entry.owner != binding.owner || entry.key != binding.key);
        if !binding.action.is_empty() {
            self.overrides.push(binding);
        }
    }

    /// Drop the overrides of one owner.
    pub fn clear_overrides(&mut self, owner: Option<u64>) {
        self.overrides.retain(|entry| entry.owner != owner);
    }
}

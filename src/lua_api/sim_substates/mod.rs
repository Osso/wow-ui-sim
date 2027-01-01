//! Small admin-facing SimState sub-structs — separated from
//! `state.rs` so the main `SimState` definition + default/new machinery
//! stays readable.
//!
//! Everything here is a data holder owned by `SimState`: the public
//! API surface for each struct is defined by `A_Admin.Set*` setters
//! and the corresponding `C_*`/global probes in `lua_api::globals`.

pub use sim_base::lua_api::sim_substates::BattlefieldQueue;
pub use sim_base::lua_api::sim_substates::BattlefieldStatus;
pub use sim_base::lua_api::sim_substates::BattlemasterOffer;
pub use sim_base::lua_api::sim_substates::BindingBody;
pub use sim_base::lua_api::sim_substates::ChatChannel;
pub use sim_base::lua_api::sim_substates::ChatWindow;
pub use sim_base::lua_api::sim_substates::ClickBinding;
pub use sim_base::lua_api::sim_substates::FactionEntry;
pub use sim_base::lua_api::sim_substates::GameClock;
pub use sim_base::lua_api::sim_substates::GossipOption;
pub use sim_base::lua_api::sim_substates::GossipQuestRow;
pub use sim_base::lua_api::sim_substates::GossipState;
pub use sim_base::lua_api::sim_substates::Keybindings;
pub use sim_base::lua_api::sim_substates::LfgListCounts;
pub use sim_base::lua_api::sim_substates::LootMethodState;
pub use sim_base::lua_api::sim_substates::MessageLogEntry;
pub use sim_base::lua_api::sim_substates::ModifierKeys;
pub use sim_base::lua_api::sim_substates::MouseButtons;
pub use sim_base::lua_api::sim_substates::NetStats;
pub use sim_base::lua_api::sim_substates::PendingRelease;
#[cfg(not(feature = "client-wrath"))]
pub use sim_base::lua_api::sim_substates::PetBattlePet;
#[cfg(not(feature = "client-wrath"))]
pub use sim_base::lua_api::sim_substates::PetBattleState;
pub use sim_base::lua_api::sim_substates::PetOrder;
pub use sim_base::lua_api::sim_substates::PetSpell;
pub use sim_base::lua_api::sim_substates::PetState;
pub use sim_base::lua_api::sim_substates::PetVitals;
pub use sim_base::lua_api::sim_substates::RatedQueue;
pub use sim_base::lua_api::sim_substates::TorghastState;
pub use sim_base::lua_api::sim_substates::TradeState;
pub use sim_base::lua_api::sim_substates::VoiceChannel;
pub use sim_base::lua_api::sim_substates::VoiceChatState;
pub use sim_base::lua_api::sim_substates::VoiceMember;
mod archaeology;
mod arrow_callouts;
mod chords;
mod gardenweald;
mod quest_log;
mod viewed_artifact;
mod wow_labs;

pub use archaeology::{ArchaeologyArtifact, ArchaeologyRace, ArchaeologyState, SelectedArtifact};
pub use arrow_callouts::{ArrowCalloutInfo, ArrowCalloutState};
pub use chords::BindingChord;
pub use gardenweald::GardenwealdState;
#[cfg(feature = "client-wrath")]
pub use quest_log::WrathQuestRow;
pub use quest_log::{
    QuestBounty, QuestLogEntry, QuestLogState, QuestRewardCurrency, QuestRewardItem,
    QuestRewardSkill, QuestRewardSpell, QuestRewardValues,
};
pub use viewed_artifact::{
    ArtifactAppearanceInfo, ArtifactAppearanceSetInfo, ArtifactArtInfo, ArtifactPowerInfo,
    ColorRgb, MetaPowerEntry, RelicSlotInfo, ViewedArtifactState,
};
pub use wow_labs::{
    WowLabsAreaInfo, WowLabsCircleInfo, WowLabsDataManagerState, WowLabsMatchmakingState,
    WowLabsPartyInvite, WowLabsPartyMember, WowLabsPoint, WowLabsState,
};

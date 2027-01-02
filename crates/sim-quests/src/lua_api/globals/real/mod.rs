//! Real modeled Lua global surfaces.
//!
//! Modules here expose non-`C_*` Lua globals or mixins backed by simulator
//! state/behavior. Unmodeled compatibility defaults belong under
//! `lua_api::workarounds::{temporary,permanent}` instead.

pub mod achievement_eligibility;
pub mod achievement_ui_access;
pub mod admin_fields;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath",
    classic_client_api
))]
pub mod battle_net_friends;
pub mod bnet_blocked_list;
pub mod classic_quest_rewards;
pub mod death_release;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod difficulty_info;
#[cfg(not(feature = "client-wrath"))]
pub mod difficulty_selection;
#[cfg(feature = "client-wowforever")]
pub mod forever_difficulty_info;
#[cfg(modern_retail_api)]
pub mod forever_stat_contributions;
pub mod gossip_probes;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
pub mod instance_legacy;
#[cfg(feature = "interaction-dialogs")]
pub mod interaction_dialogs;
#[cfg(any(feature = "client-wrath", classic_client_api))]
pub mod legacy_quest_log;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod legacy_reputation;
pub mod lfd_lock_requests;
pub mod merchant_purchases;
#[cfg(not(feature = "client-wrath"))]
pub mod neutral_faction;
pub mod player_requests;
pub mod protected_globals;
#[cfg(not(feature = "client-wrath"))]
pub mod pvp_requests;
pub mod quest_dialog;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
pub mod quest_faction_group;
#[cfg(not(feature = "client-wrath"))]
pub mod quest_giver;
#[cfg(not(feature = "client-wrath"))]
pub mod quest_giver_requests;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod quest_objective_info;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub mod quest_reward_reads;
pub mod quest_reward_values;
pub mod quest_spell_target;
#[cfg(not(modern_retail_api))]
pub(crate) mod reputation_placeholder_rows;
pub mod stdlib_arguments;
pub mod taxi_map;
pub mod texture_result;
pub mod timerunning;
#[cfg(any(feature = "client-wrath", feature = "client-mists"))]
pub mod tracked_achievements;
#[cfg(feature = "client-wrath")]
pub mod wrath_achievements;
#[cfg(feature = "client-wrath")]
pub mod wrath_globals;
#[cfg(feature = "client-wrath")]
pub mod wrath_quest_dialog;

#[cfg(not(feature = "client-wrath"))]
const DIFFICULTY_INFO_USAGE: &str = "Usage: local name, instanceType, isHeroic, isChallengeMode, displayHeroic, displayMythic, toggleDifficultyID, isLFR, minPlayers, maxPlayers, isUserSelectable = GetDifficultyInfo(difficultyID)";
#[cfg(not(feature = "client-wrath"))]
const LEGACY_DIFFICULTY_USAGE: &str = "Usage: local result = IsLegacyDifficulty(difficultyID)";

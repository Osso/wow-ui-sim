pub mod bag_placement;
pub mod c_achievement_info_relations;
pub mod c_achievement_telemetry;
pub mod c_adventure_journal;
pub mod c_allied_races;
pub mod c_ardenweald_gardening;
pub mod c_area_poi_info;
pub mod c_calendar;
pub mod c_campaign_info;
pub mod c_chromie_time;
pub mod c_content_tracking;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_contribution_collector;
pub mod c_death_info;
pub mod c_death_recap;
pub mod c_delves_entrance;
pub mod c_dungeon_score_rarity;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub mod c_encounter_journal_difficulty;
pub mod c_encounter_journal_loot;
pub mod c_encounter_journal_map;
pub mod c_encounter_timeline;
pub mod c_event_scheduler;
#[cfg(modern_retail_api)]
pub mod c_garrison_adventures;
#[cfg(feature = "garrison-host-inputs")]
pub mod c_garrison_combat_log_spell;
#[cfg(modern_retail_api)]
pub mod c_garrison_damage_classes;
#[cfg(feature = "garrison-host-inputs")]
pub mod c_garrison_follower_xp;
#[cfg(feature = "garrison-host-inputs")]
pub mod c_garrison_followers;
#[cfg(feature = "garrison-host-inputs")]
pub mod c_garrison_landing_page;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_garrison_mission_lists;
#[cfg(feature = "garrison-host-inputs")]
pub mod c_garrison_missions;
#[cfg(feature = "garrison-host-inputs")]
pub mod c_garrison_shipments;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_garrison_talents;
#[cfg(feature = "garrison-host-inputs")]
pub mod c_garrison_trees;
pub mod c_gossip_dialog;
#[cfg(not(feature = "client-wrath"))]
pub mod c_gossip_info_poi;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_islands_queue;
pub mod c_lfg_info;
pub mod c_lfg_list_search;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_lore_text;
pub mod c_major_factions;
pub mod c_map;
pub mod c_map_bounties;
pub mod c_map_exploration_info;
pub mod c_minimap_quest_blob;
pub mod c_minimap_tracking;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub mod c_navigation;
pub mod c_party_info;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub mod c_player_choice;
pub mod c_player_interaction_manager;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod c_prey;
pub mod c_quest_hub;
pub mod c_quest_info_system;
pub mod c_quest_log;
pub mod c_quest_log_watches;
pub mod c_quest_offer;
#[cfg(not(feature = "client-wrath"))]
pub mod c_quest_session;
pub mod c_reputation;
pub mod c_scenario_info;
pub mod c_soulbind_tree;
pub mod c_sound;
pub mod c_spell;
pub mod c_store_secure_vas;
pub mod c_super_track;
#[cfg(modern_retail_api)]
pub mod c_talking_head;
pub mod c_taxi_map;
pub mod c_timerunning_ui;
pub mod c_ui_color;
pub mod c_weekly_rewards;
pub(crate) mod c_zone_ability_icon;
pub mod challenge_run;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod covenant_display;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod default_zone_channels;
pub mod forever_talents;
pub mod game_mode_display;
#[cfg(feature = "garrison-host-inputs")]
pub mod garrison_catalogue;
#[cfg(feature = "garrison-host-inputs")]
pub mod garrison_spell_targets;
#[cfg(feature = "garrison-host-inputs")]
pub mod garrison_values;
#[cfg(community_api)]
pub mod guild_achievements;
pub mod helpers;
pub mod item_location;
pub mod item_quality_color;
pub mod item_spell;
pub mod item_upgrade_eligibility;
#[cfg(any(
    feature = "retail-12-1-0",
    feature = "client-wowforever",
    feature = "client-mists"
))]
pub(crate) use sim_base::c_api::map_difficulty;
#[cfg(feature = "client-mists")]
pub mod mists_faction_catalog;
#[cfg(feature = "client-mists")]
pub(crate) mod mists_reputation;
#[cfg(feature = "client-mists")]
pub mod mists_reputation_list;
pub mod new_items;
pub mod number_argument;
pub mod perks_activities;
pub mod quest_difficulty;
pub mod quest_map_observations;
pub mod quest_objectives;
pub mod quest_readiness;
pub mod quest_reward_currencies;
pub mod quest_reward_spells;
pub mod reputation_admin;
pub mod reputation_model;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod scenario_observations;
pub mod store_guid;
pub mod store_vas_model;
pub mod task_quest;
pub mod ui_widget_manager;
#[cfg(vanilla_client_api)]
pub(crate) mod vanilla_reputation;
pub mod vignette_info;
pub(crate) use helpers::parse_numeric_string;
pub mod restricted_actions;
pub(crate) use helpers::ensure_namespace;
pub(crate) use helpers::global_val;

pub mod lfg_proposal_catalog;

pub mod action_bar_state;
pub mod action_highlights;
pub mod admin_fields;
pub mod bnet_blocked_list;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath",
    classic_client_api
))]
pub mod bnet_friend_actions;
#[cfg(any(feature = "client-wrath", classic_client_api))]
pub mod classic_crafting;
#[cfg(any(feature = "client-wrath", classic_client_api))]
pub mod classic_pet_stable;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub mod classic_spellbook;
pub mod combat_probes;
pub mod combat_stats;
pub mod cursor_model;
pub mod cursor_presentation;
pub mod death_release;
#[cfg(modern_retail_api)]
pub mod essence;
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
pub mod glue_feature_status;
pub mod glue_state;
pub mod glyph_state;
pub mod heal_prediction;
pub mod heal_prediction_inputs;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod inspect_honor;
#[cfg(feature = "interaction-dialogs")]
pub mod interaction_dialogs;
#[cfg(classic_client_api)]
pub mod known_spell_names;
#[cfg(classic_client_api)]
mod legacy_spell_book_verbs;
#[cfg(not(modern_retail_api))]
pub mod legacy_spell_class;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
mod legacy_talent_actions;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod legacy_talents;
pub mod macro_getters;
pub mod macro_mutations;
#[cfg(feature = "client-mists")]
pub mod mists_eclipse;
#[cfg(feature = "client-mists")]
pub mod mists_pet_specialization;
pub mod modifier_keys;
pub mod net_stats;
pub mod pet_bar;
pub mod pet_spell_book;
pub mod pet_stats;
pub mod player_actions;
pub mod portraits;
pub mod power_bar_timers;
pub mod protected_globals;
pub mod publication_12_0_0;
pub mod publication_unit_12_0_0;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod pvp_talent_info;
#[cfg(not(feature = "client-wrath"))]
pub mod runes;
pub mod shapeshift;
pub mod source_location;
pub mod specialization_helpers;
pub mod specialization_legacy;
#[cfg(feature = "retail-12-1-5")]
pub mod specialization_system;
pub mod spell_autocast;
#[cfg(not(feature = "client-wrath"))]
pub mod spell_base_cooldown;
pub mod spell_confirmation_prompts;
pub mod spell_flyout_legacy;
pub mod spell_intro;
#[cfg(not(feature = "retail-12-0-0"))]
pub mod spell_tabs;
pub mod stdlib_arguments;
pub mod table_freeze;
pub mod talent_wipe;
pub mod texture_result;
pub mod totems;
#[cfg(feature = "charged-power-points")]
pub mod unit_charged_power_points;
#[cfg(classic_client_api)]
pub mod unit_health_knowledge;
pub mod unit_interaction;
#[cfg(any(modern_retail_api, classic_client_api))]
pub mod unit_observations;
#[cfg(community_api)]
pub mod unit_power_bars;
#[cfg(community_api)]
pub mod unit_power_display_mod;
#[cfg(feature = "aura-containers")]
pub mod unit_relationships;
pub mod unit_roles;
pub mod unit_roles_assignment;
pub mod unit_secret_predicates;
pub mod unit_server_values;
pub mod unit_speed;
#[cfg(any(
    feature = "client-wowforever",
    all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    )
))]
pub mod unit_spell_target_name;
#[cfg(not(feature = "client-wrath"))]
pub mod unit_stagger;
pub mod unit_threat;
pub mod vehicle_possession;
pub mod vehicle_seats;
#[cfg(feature = "client-wrath")]
pub mod wrath_globals;
#[cfg(feature = "client-wrath")]
pub mod wrath_legacy;
pub mod wrath_spell_slots;
#[cfg(feature = "client-wrath")]
pub mod wrath_spellbook;

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod closest_unit_position;

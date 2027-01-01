pub mod bit_library;
#[cfg(not(feature = "client-wrath"))]
pub mod break_up_large_numbers;
pub mod build_info;
#[cfg(not(feature = "client-wrath"))]
pub mod camera_fov_defaults;
pub mod character_list_flags;
pub mod classic_cinematic;
pub mod client_info;
pub mod combo_points;
pub mod companions;
#[cfg(not(feature = "client-wrath"))]
pub mod configuration_warnings;
pub mod console_presentation;
pub mod cursor_model;
pub mod cursor_presentation;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod dangerous_scripts;
pub mod debug_environment;
#[cfg(not(feature = "client-wrath"))]
mod debug_locals;
pub mod debug_stack;
pub mod display_scale;
#[cfg(modern_retail_api)]
pub mod essence;
#[cfg(not(feature = "client-wrath"))]
pub mod event_callbacks;
#[cfg(not(feature = "client-wrath"))]
pub mod expansion_display;
pub mod fast_string_sub;
#[cfg(not(feature = "client-wrath"))]
pub mod file_ids;
pub mod game_clock;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub mod game_message_info;
#[cfg(any(feature = "client-wrath", modern_retail_api))]
pub mod gaming_mouse;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod glancing;
pub mod global_observations;
pub mod global_text;
#[cfg(not(feature = "client-wrath"))]
pub mod input_interface;
#[cfg(feature = "client-wrath")]
pub mod legacy_gamma;
#[cfg(not(modern_retail_api))]
pub mod legacy_skills;
#[cfg(feature = "client-wrath")]
pub(crate) mod legacy_sound;
pub mod legacy_tutorials;
pub mod lfd_deserter;
pub mod locale_info;
pub(crate) mod lua_time;
pub mod math_extensions;
pub mod merchant_buyback;
pub mod mixins;
pub mod modifier_keys;
#[cfg(not(feature = "client-wrath"))]
pub mod name_declension;
#[cfg(feature = "client-wowforever")]
pub mod name_reservation;
pub mod performance_inputs;
pub mod performance_metrics;
pub mod performance_observations;
pub mod player_facing;
pub mod player_identity;
pub mod player_languages;
#[cfg(not(feature = "client-wrath"))]
pub mod player_old_queries;
pub mod player_probes;
pub mod preferred_interact;
pub mod protected_globals;
pub mod publication_12_0_0;
pub mod region;
pub mod release_timer;
pub mod run_binding;
#[cfg(modern_retail_api)]
pub mod script_bucket_limits;
pub mod secure_helpers;
pub mod secure_references;
pub mod session_exit;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod session_logging;
pub mod shapeshift;
#[cfg(feature = "simulated-mouse-input")]
pub mod simulate_mouse;
pub mod sound_drivers;
pub mod source_location;
pub mod spell_confirmation_prompts;
#[cfg(not(modern_retail_api))]
pub mod spirit_regen;
pub mod stdlib_arguments;
#[cfg(not(feature = "client-wrath"))]
pub mod string_edit_distance;
#[cfg(modern_retail_api)]
pub mod string_extensions;
#[cfg(not(feature = "client-wrath"))]
pub mod survey_cases;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod system_events;
pub mod table_extensions;
pub mod table_freeze;
pub mod table_remove_multi;
pub mod template_queries;
pub mod texture_result;
pub mod unit_secret_predicates;
pub mod utf8_case;
pub mod web_ticket;
pub mod window_mode;
#[cfg(feature = "client-wrath")]
pub mod wrath_globals;
#[cfg(feature = "client-wrath")]
pub mod wrath_legacy;
#[cfg(not(modern_retail_api))]
pub mod wrath_legacy_state;
#[cfg(feature = "client-wrath")]
pub mod wrath_map_arrows;
#[cfg(feature = "client-wrath")]
pub mod wrath_server_lists;
#[cfg(feature = "client-wrath")]
pub mod wrath_startup_queries;
pub mod xp_honor_rest;

pub mod classic_bank;
pub mod classic_keyring;

#[cfg(feature = "cinematic-summary")]
pub mod cinematic_summary;

#[cfg(not(feature = "client-wrath"))]
pub mod set_role_button;
#[cfg(not(feature = "client-wrath"))]
pub mod world_presence;

pub mod widget_metatables;

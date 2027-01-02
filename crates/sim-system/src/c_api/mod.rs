#[cfg(not(feature = "client-wrath"))]
pub mod c_behavioral_messaging;
#[cfg(feature = "retail-12-1-5")]
pub mod c_cinematic_list;
pub mod c_function_containers;
#[cfg(ptr_forever_api)]
pub mod c_skill_info;
pub mod c_tooltip_info_currency;
pub mod chr_select_screen_data;
pub mod class_catalog;
pub mod collections_availability;
pub mod color_conversions;
pub mod credits;
pub mod emotes;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod event_toasts;
pub mod experience_preset;
pub(crate) mod game_mode;
pub mod game_mode_display;
pub(crate) mod game_rules_personal_resource;
pub(crate) mod game_rules_strata;
pub(crate) mod game_rules_visibility;
pub mod item_descriptor;
#[cfg(modern_retail_api)]
pub mod modern_retail_functions;
pub mod mount_summon;
#[cfg(not(feature = "client-wrath"))]
pub mod performance_bar;
#[cfg(feature = "client-ptr")]
pub mod ptr_functions;
pub mod ptr_i4_game_rules;
pub mod reincarnation;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod scenario_observations;
#[cfg(feature = "client-ptr")]
pub mod talebound;
pub(crate) mod turn_strafe;
pub mod video_capabilities;
pub mod video_texture_capability;
pub mod video_window;

pub mod abbreviated_number_formatter;
pub mod absent_namespaces;
pub mod addon_message_prefixes;
#[cfg(community_api)]
pub mod addon_messages;
pub mod ammo_slot;
pub mod aura_cancellation;
pub mod c_addon_profiler;
pub mod c_allied_races;
pub mod c_arrow_callout_manager;
pub mod c_battle_net;
pub mod c_calendar;
pub mod c_click_bindings;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_client_scene;
pub mod c_color_overrides;
pub mod c_console;
pub mod c_creature_info;
pub mod c_curve_util;
pub mod c_cvar_info;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub mod c_cvar_readiness;
pub mod c_date_and_time;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod c_debug;
pub mod c_district_utils;
#[cfg(any(feature = "client-wowforever", feature = "client-ptr"))]
mod c_edit_mode;
pub mod c_edit_mode_cache;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_end_of_match_ui;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_expansion_trial;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_frame_manager;
pub mod c_game_rules;
pub mod c_housing;
pub mod c_input_interface_style;
pub mod c_intl;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod c_key_bindings;
#[cfg(modern_retail_api)]
pub mod c_level_squish;
#[cfg(feature = "rest-policy-flags")]
pub mod c_limited_input;
#[cfg(modern_retail_api)]
pub mod c_live_event;
#[cfg(not(feature = "client-wrath"))]
pub mod c_lobby_matchmaker_info;
pub mod c_log;
pub mod c_mac_options;
pub mod c_photo_sharing;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod c_ping_texture_kits;
pub mod c_player_info_guid;
pub mod c_player_info_name_policy;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_player_info_travelers_log;
pub mod c_player_interaction_manager;
#[cfg(modern_retail_api)]
pub mod c_prototype_dialog;
pub mod c_pvp;
pub mod c_roleset;
#[cfg(classic_client_api)]
pub mod c_seasons;
pub mod c_secrets;
pub mod c_settings_util;
pub mod c_social_ui;
pub mod c_soulbind_tree;
pub mod c_sound;
pub mod c_spell;
pub mod c_stable_info;
pub mod c_string_util;
pub mod c_string_util_decimal;
#[cfg(feature = "client-wowforever")]
pub mod c_swing_timer;
#[cfg(modern_retail_api)]
pub mod c_system_visibility_manager;
pub mod c_trade_info;
pub mod c_ui;
pub mod c_ui_color;
pub mod c_ui_file_asset;
#[cfg(modern_retail_api)]
pub mod c_unavailable_services;
pub mod c_weather;
pub mod c_widget;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_wow_survey;
pub mod c_xml_util;
pub mod charge_state;
#[cfg(not(modern_retail_api))]
pub mod classic_tracking;
pub mod cooldown_duration;
pub mod crafting_input;
pub mod creature_family;
pub mod creature_type;
pub mod cursor_return;
pub(crate) mod cvar_write_policy;
pub mod encoding_util;
pub mod external_event_url;
pub mod forever_startup;
pub mod generic_widget_display;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub mod intl_native;
pub mod item_location;
pub mod item_spell;
pub mod level_link;
pub mod luaobject;
#[cfg(classic_client_api)]
pub mod mists_r88ah;
#[cfg(classic_client_api)]
pub mod mists_r88ai;
pub mod modified_instance;
#[cfg(feature = "native-duration-formatting")]
pub mod native_icu;
pub mod new_items;
pub mod numeric_formatter;
#[cfg(any(
    feature = "numeric-rule-formatters",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod numeric_rule_formatter;
pub mod on_update_modes;
#[cfg(feature = "retail-12-0-5")]
pub mod patch_12_0_5_enums;
pub mod ptr_edit_mode_enums;
pub mod seconds_formatter;
#[cfg(not(feature = "client-wrath"))]
pub mod secure_transfer;
pub mod spell_overrides;
#[cfg(modern_retail_api)]
pub mod startup_service_observations;
#[cfg(feature = "timed-signal-maps")]
pub mod timed_signal_map;
pub mod unit_aura_access;
#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_debug_window;

#[cfg(modern_retail_api)]
pub mod c_game_pad;
pub(crate) mod c_game_pad_retail;
#[cfg(ptr_forever_api)]
pub mod c_gamepad_ui;
#[cfg(feature = "client-wowforever")]
pub(crate) mod forever_edit_mode_enums;
#[cfg(feature = "client-wowforever")]
pub(crate) mod forever_finite_constants;
#[cfg(ptr_forever_api)]
pub mod forever_tutorial_and_names;
#[cfg(modern_retail_api)]
pub mod gamepad_configuration;
#[cfg(modern_retail_api)]
pub mod gamepad_runtime;
pub mod voice_provider_enum;

pub mod c_tts_settings;
pub mod helpers;
pub mod number_argument;
pub(crate) use helpers::parse_numeric_string;
pub mod registration;
pub mod restricted_actions;
#[cfg(feature = "retail-12-0-5")]
pub(crate) use helpers::ensure_enum_table;
pub(crate) use helpers::ensure_namespace;
pub(crate) use helpers::ensure_namespace_table_field;
pub(crate) use helpers::ensure_secure_namespace;
pub(crate) use helpers::global_val;
#[cfg(not(feature = "timed-signal-maps"))]
pub(crate) use helpers::mark_namespace_keys_removed;
pub(crate) use helpers::set_global_val;
pub(crate) use helpers::set_namespace_member;

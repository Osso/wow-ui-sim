pub mod action_button_hover;
pub mod action_combat_range_check;
pub mod action_macros;
#[cfg(not(feature = "client-wrath"))]
pub mod action_range_check;
pub mod action_repeat;
pub(crate) mod action_slot;
#[cfg(feature = "action-spell-range")]
pub mod action_spell_range;
pub mod action_usability;
pub mod aura_cancellation;
#[cfg(not(feature = "client-wrath"))]
pub mod aura_duration;
pub mod aura_filter;
#[cfg(modern_retail_api)]
pub mod aura_stat_changes;
pub mod c_action_bar;
pub mod c_action_bar_counts;
#[cfg(feature = "retail-12-0-5")]
pub(crate) mod c_action_bar_loss_of_control;
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-wowforever",
    classic_client_api
))]
pub mod c_action_bar_queries;
pub mod c_action_bar_spell_slots;
#[cfg(not(feature = "client-wrath"))]
pub mod c_assisted_combat_action;
pub mod c_calendar;
pub mod c_class_color;
#[cfg(not(feature = "client-wrath"))]
pub mod c_class_trial;
#[cfg(modern_retail_api)]
pub mod c_click_bindings_spell;
pub mod c_club;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod c_combat_audio_alert;
pub mod c_combat_text;
pub mod c_cooldown_viewer;
pub mod c_creature_info;
pub mod c_curve_util;
#[cfg(not(feature = "client-wrath"))]
pub mod c_flyout;
pub mod c_friend_list;
pub mod c_game_rules;
#[cfg(ptr_forever_api)]
pub mod c_gamepad_ui;
pub mod c_instance_encounter;
pub mod c_lfg_info;
pub mod c_login;
pub mod c_loss_of_control;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    classic_client_api
))]
pub mod c_macro;
#[cfg(modern_retail_api)]
pub mod c_pet_forever;
pub mod c_pet_talent_tree;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod c_ping_cooldown;
pub mod c_ping_secure;
pub mod c_player_interaction_manager;
pub mod c_pvp;
pub mod c_secrets;
pub mod c_spec;
pub mod c_spectating_ui;
pub mod c_spell;
pub mod c_spell_activation_overlay;
pub mod c_spell_book;
#[cfg(feature = "spell-classification-queries")]
pub mod c_spell_classification;
#[cfg(any(feature = "retail-12-0-0", spell_display_api))]
pub mod c_spell_counts;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_spell_deadly_debuff;
pub mod c_spell_diminish;
#[cfg(feature = "maw-power-model")]
pub mod c_spell_maw_powers;
pub mod c_stable_info;
pub mod c_tooltip_comparison;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_tooltip_info_pvp_talent;
pub mod c_trait_system;
pub mod c_ui_color;
#[cfg(any(feature = "unit-aura-queries", classic_client_api))]
pub mod c_unit_aura_altered_form;
pub mod c_unit_aura_classification;
#[cfg(feature = "unit-aura-queries")]
pub mod c_unit_aura_cooldown_spells;
#[cfg(feature = "unit-aura-queries")]
pub mod c_unit_aura_dispel_color;
#[cfg(feature = "unit-aura-queries")]
pub mod c_unit_aura_display_count;
#[cfg(any(feature = "unit-aura-queries", classic_client_api))]
pub mod c_unit_aura_filter_query;
#[cfg(feature = "unit-aura-queries")]
pub mod c_unit_aura_index_queries;
#[cfg(feature = "unit-aura-queries")]
pub mod c_unit_aura_slot_enumeration;
#[cfg(feature = "unit-aura-queries")]
pub mod c_unit_aura_slot_query;
#[cfg(feature = "unit-aura-queries")]
pub mod c_unit_aura_spell_queries;
#[cfg(feature = "aura-instance-enumeration")]
pub mod c_unit_auras;
pub mod charge_state;
pub mod class_catalog;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(crate) mod class_talent_commands;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod class_talent_commit;
#[cfg(modern_retail_api)]
pub mod class_talent_configs;
#[cfg(modern_retail_api)]
pub mod class_talent_load;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod class_talent_save;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod classic_professions;
#[cfg(classic_client_api)]
pub mod classic_secrets;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod classic_talents;
#[cfg(not(modern_retail_api))]
pub mod classic_tracking;
pub mod combat_audio_enabled;
pub mod combat_audio_spec_setting_enum;
#[cfg(not(feature = "client-wrath"))]
pub mod combat_audio_throttle;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod companion_config;
pub mod cooldown_duration;
pub mod creature_family;
pub mod cursor_hold;
pub mod duration_clock;
pub mod duration_text_binding;
pub mod experience_preset;
pub mod forever_talents;
pub mod guild_charter;
pub mod helpers;
pub mod inspect_talents;
pub mod item_count;
pub mod item_descriptor;
pub mod item_location;
pub mod item_spell;
#[cfg(feature = "client-mists")]
pub mod legacy_spell_book;
#[cfg(modern_retail_api)]
pub mod legacy_talent_globals;
#[cfg(modern_retail_api)]
pub mod legacy_talent_tiers;
pub mod loss_of_control;
pub mod luaobject;
#[cfg(feature = "client-mists")]
pub mod mists_glyphs;
#[cfg(feature = "client-mists")]
pub mod mists_talents;
pub mod mount_summon;
#[cfg(feature = "native-duration-formatting")]
pub mod native_icu;
pub mod new_items;
pub mod number_argument;
#[cfg(any(
    feature = "numeric-rule-formatters",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod numeric_rule_formatter;
pub mod owned_stock;
pub mod pet_orders;
pub mod private_aura_callbacks;
pub mod private_aura_data;
#[cfg(not(feature = "client-wrath"))]
pub mod private_aura_queries;
#[cfg(not(feature = "client-wrath"))]
pub mod private_aura_sounds;
#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
pub mod profession_catalog;
pub mod quest_objectives;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod scenario_observations;
pub mod seconds_formatter;
#[cfg(any(feature = "client-wowforever", vanilla_client_api))]
pub mod specialization_system;
pub mod spell_affordability;
#[cfg(feature = "base-spell-relationships")]
pub mod spell_base;
mod spell_cooldown_output;
pub mod spell_overrides;
pub mod spell_tooltip;
pub mod spell_tooltip_cooldown;
pub mod spell_tooltip_cost;
#[cfg(feature = "client-mists")]
pub mod talent_clear;
pub mod talent_spell;
pub mod target_spell;
pub mod tooltip_data;
pub mod tooltip_getter_args;
#[cfg(modern_retail_api)]
pub mod trait_currency_reset;
pub mod unit_aura_access;
#[cfg(modern_retail_api)]
pub(crate) mod unit_comparison;
pub(crate) use helpers::parse_numeric_string;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use helpers::read_untainted_signed32;
pub(crate) use helpers::{
    read_untainted_signed32_argument, read_untainted_string_argument,
    read_untainted_truthy_argument,
};
#[cfg(feature = "retail-12-0-0")]
pub mod patch_retired_members;
#[cfg(feature = "retail-12-1-5")]
pub(crate) use patch_retired_members::mark_retail_table_util_retirement;
pub mod restricted_actions;

pub(crate) use helpers::ensure_enum_table;
pub(crate) use helpers::ensure_namespace;
pub(crate) use helpers::ensure_namespace_table_field;
#[cfg(feature = "aura-instance-enumeration")]
pub(crate) use helpers::ensure_paired_table_field;
#[cfg(all(modern_retail_api, not(feature = "client-wrath")))]
pub(crate) use helpers::ensure_secure_namespace;
pub(crate) use helpers::global_val;
#[cfg(any(
    all(feature = "maw-power-model", feature = "maw-power-rarity-info"),
    feature = "aura-instance-enumeration",
    feature = "retail-12-1-5",
    not(modern_retail_api)
))]
pub(crate) use helpers::mark_namespace_keys_removed;
pub(crate) use helpers::set_namespace_member;
pub(crate) mod flyout_info;

//! Tests for global WoW API functions and pre-created global frames.
//!
//! Split into focused submodules:
//! - `global_functions` — pure utility globals (locale, build info, string
//!   helpers, hooksecurefunc, Mixin, presence checks).
//! - `frames_and_attributes` — UIParent, CreateFrame, CreateTexture, attribute
//!   propagation, Lua library names.
//! - `startup_globals` — value/return shape of legacy global functions
//!   (UnitPower, GetTime, ACTIONBAR_HOTKEY_FONT_COLOR, etc.).
//! - `startup_namespaces` — `C_*` namespace surfaces created during bootstrap.
//! - `runtime_subsystems` — text helpers, scroll scripts, C_Texture/atlas,
//!   animation runtime, gamepad cursor, unit state, popup/tooltip frames.

macro_rules! current_retail_ptr_test_modules {
    ($($module:item)*) => {
        $(
            #[cfg(any(feature = "client-ptr", feature = "client-retail"))]
            $module
        )*
    };
}

current_retail_ptr_test_modules! {
    mod patch_12_0_0_adv_fly_cvar_values;
    mod patch_12_0_0_changed_startup_values;
    mod patch_12_0_0_charter_neighborhood_rename_error;
    mod patch_12_0_0_cvar_removals;
    mod patch_12_0_0_guild_neighborhood_error_constants;
    mod patch_12_0_0_guild_neighborhood_rename_error;
    mod patch_12_0_0_housing_favor_update_source_enums;
    mod patch_12_0_0_housing_favor_update_type_enums;
    mod patch_12_0_0_housing_recent_ally_error_constants;
    mod patch_12_0_0_item_creation_context_additions;
    mod patch_12_0_0_item_creation_context_removals;
    mod patch_12_0_0_mount_journal_nameplate_cvar_values;
    mod patch_12_0_0_nameplate_cvar_changed_values;
    mod patch_12_0_0_pet_journal_overlay_tracker_cvar_values;
    mod patch_12_0_0_removed_global_constants;
    mod patch_12_0_0_ui_enum_metadata;
    mod patch_12_1_5_intl_normalization;
    mod patch_12_1_5_weather_type_enums;
}

// `Enum` has these tables, but no captured client does. They go with the tables.
#[cfg(all(feature = "retail-12-0-0", not(feature = "retail-12-0-5")))]
mod patch_12_0_0_chat_combat_audio_enums;
#[cfg(all(feature = "retail-12-0-0", not(feature = "retail-12-0-5")))]
mod patch_12_0_0_dungeon_encounter_creature_flags_enums;
#[cfg(all(feature = "retail-12-0-0", not(feature = "retail-12-0-5")))]
mod patch_12_0_0_dungeon_encounter_flags_enums;
#[cfg(all(feature = "retail-12-0-0", not(feature = "retail-12-0-5")))]
mod patch_12_0_0_dungeon_encounter_trigger_type_enums;
#[cfg(all(feature = "retail-12-0-0", not(feature = "retail-12-0-5")))]
mod patch_12_0_0_housing_catalog_entry_subtype_enums;

mod account_state_flags;
#[cfg(feature = "retail-12-0-0")]
mod caa_constants;
mod combat_log_object;
mod frames_and_attributes;
mod global_functions;
mod housing_event_dispatch;
mod housing_result;
mod item_collection_secret_aspects;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_active_lfg_dungeon;
mod patch_12_1_5_aura_application_options;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_aura_caster_guid;
mod patch_12_1_5_aura_caster_name_options;
mod patch_12_1_5_bag_forbidden_enums;
// 12.1.7 (PTR) names many of the reserved members.
#[cfg(feature = "client-retail")]
mod patch_12_1_5_bonus_stat_index_enums;
mod patch_12_1_5_cooldown_thresholds;
#[cfg(any(
    feature = "client-ptr",
    feature = "client-retail",
    feature = "client-wowforever"
))]
mod patch_12_1_5_create_frame_options;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_fragment_id_enums;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
mod patch_12_1_5_housing_result_enums;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_intl_breaks;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_intl_casing;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_intl_character_properties;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_intl_collation;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_intl_enums;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_intl_length;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_intl_plurals;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_intl_titlecase;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_intl_transform;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_locale_context;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_player_data_flag_enums;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_script_throttle_mock;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_string_extensions;
mod patch_12_1_5_table_count_info;
#[cfg(not(feature = "client-wrath"))]
mod patch_12_1_5_table_freeze;
mod patch_12_1_5_table_util_removal;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_tiered_entrance_enums;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_tooltip_line_enums;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_training_grounds;
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
mod patch_12_1_5_transmog_illusion_flags;
#[cfg(any(
    feature = "client-ptr",
    feature = "client-retail",
    feature = "client-wowforever"
))]
mod patch_12_1_5_weather;

mod patch_12_0_0_small_enums;
mod patch_12_0_7_edit_mode_enum_values;
#[cfg(feature = "retail-12-1-5")]
mod patch_12_1_5_math_extensions;
#[cfg(feature = "retail-12-1-5")]
mod patch_12_1_5_table_extensions;
mod patch_12_1_service_payloads;
mod runtime_subsystems;
mod startup_globals;
mod startup_namespaces;
mod transmog_outfit_enums;

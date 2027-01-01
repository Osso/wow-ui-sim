//! C_* namespace implementations.
//!
//! Real/state-backed surfaces live at the root of this module. Intentionally
//! unsupported compatibility gaps stay isolated under `permanent_shims`.

#[cfg(any(modern_retail_api, feature = "client-mists"))]
pub mod applied_item_transmog;
pub mod auction_commodity;
pub mod c_allied_races;
pub mod c_barber_shop;
pub mod c_catalog_shop;
pub mod c_catalog_shop_products;
pub mod c_character_creation;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_character_creation_customizations;
pub mod c_character_creation_naming;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_character_creation_submit;
#[cfg(feature = "client-ptr")]
pub mod c_character_creation_submit_ptr;
pub mod c_character_creation_trial_boost;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod c_dye_color;
pub mod c_edit_mode_cache;
pub mod c_heirloom;
pub mod c_housing;
pub mod c_housing_bundles;
pub mod c_login;
#[cfg(not(feature = "client-wrath"))]
pub mod c_mount_item;
pub mod c_mount_spell_lookup;
pub mod c_neighborhood_initiative;
pub mod c_perks_categories;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_perks_program;
#[cfg(not(feature = "client-wrath"))]
pub mod c_pet_battles;
pub mod c_pet_item;
pub mod c_pet_journal;
pub mod c_pet_journal_hover;
pub mod c_player_interaction_manager;
pub mod c_spell;
pub mod c_stable_info;
#[cfg(feature = "retail-12-0-5")]
pub mod c_tooltip_info_spell_mount;
pub mod class_catalog;
pub(crate) mod collection_name_search;
#[cfg(collections_api)]
pub mod collection_observation;
pub mod collections_availability;
pub mod creature_family;
pub mod item_descriptor;
pub mod journal_collected;
#[cfg(not(feature = "client-wrath"))]
pub mod mount_pickup;
pub mod mount_summon;
pub mod mount_usability;
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub mod outfit_entry;
pub mod ptr_i4_game_rules;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod scenario_observations;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub mod tooltip_info_retail_epoch_and_forever;
pub mod transmog_availability;
pub mod transmog_custom_set_import;
pub mod wardrobe_items;
// The pinned TransmogItemsDocumentation.lua declares this model on Mists, Era,
// Anniversary and Forever, in addition to the Retail API epochs.
#[cfg(collections_api)]
pub mod c_toy_box_filters;
pub mod c_toy_box_info;
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub mod c_transmog_collection;
pub mod c_transmog_latest;
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub mod c_transmog_outfit_info;
pub mod c_transmog_sets;
pub mod c_trophy;
pub mod c_ui_color;
pub mod crafting_input;
pub mod helpers;
pub mod item_location;
pub mod item_spell;
pub mod new_items;
pub mod number_argument;
#[cfg(any(feature = "retail-12-0-7", feature = "housing-room-queries"))]
pub mod patch_12_0_7_inputs;
pub(crate) use helpers::ensure_namespace;
pub(crate) use helpers::ensure_namespace_table_field;
pub(crate) use helpers::global_val;
pub(crate) use helpers::set_namespace_member;

#[cfg(not(feature = "client-wrath"))]
pub mod pet_battle_runtime_model;

#[cfg(not(feature = "client-wrath"))]
pub(crate) mod pet_battle_queue;

#[cfg(not(feature = "client-wrath"))]
mod pet_battle_effects;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod pet_battle_runtime;
#[cfg(not(feature = "client-wrath"))]
mod pet_battle_runtime_queries;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod pet_battle_stats;

#[cfg(not(feature = "client-wrath"))]
mod pet_battle_type_chart;

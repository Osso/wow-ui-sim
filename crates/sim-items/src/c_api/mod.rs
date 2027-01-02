//! C_* namespace implementations.
//!
//! Real/state-backed surfaces live at the root of this module. Intentionally
//! unsupported compatibility gaps stay isolated under `permanent_shims`.

pub mod auction_commodity;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod auction_result_reads;
pub(crate) mod azerite_essence_spell_selector;
#[cfg(black_market_api)]
pub mod c_black_market;
pub mod c_encounter_journal_loot;
pub mod c_function_containers;
pub mod c_guild_info;
pub mod c_reforge;
pub mod c_tooltip_comparison;
pub mod c_tooltip_info_artifact_power;
pub mod c_tooltip_info_azerite_essence;
pub mod c_tooltip_info_azerite_power;
pub mod c_tooltip_info_bag_child;
#[cfg(feature = "retail-12-1-5")]
pub mod c_tooltip_info_battle_pet;
pub mod c_tooltip_info_conduit;
pub mod c_tooltip_info_currency;
pub mod c_tooltip_info_enhanced_conduit;
pub mod c_tooltip_info_equipment_set;
pub mod c_tooltip_info_hyperlink;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_tooltip_info_instance_lock;
pub mod c_tooltip_info_inventory_by_id;
pub mod c_tooltip_info_item_key;
#[cfg(modern_retail_api)]
pub mod c_tooltip_info_item_sources;
pub mod c_tooltip_info_loot;
#[cfg(modern_retail_api)]
pub mod c_tooltip_info_merchant_cost;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_tooltip_info_pet_action;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod scenario_observations;
pub mod tooltip_azerite_catalog_data;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub mod tooltip_info_retail_epoch_and_forever;
// The pinned TooltipInfoDocumentation.lua:710 declares GetPvpBrawl on Retail,
// PTR and Forever; the supplied-brawl model is compiled for the same profiles.
pub mod c_tooltip_info_possession;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub mod c_tooltip_info_pvp_brawl;
pub mod c_tooltip_info_round7;
pub use c_tooltip_info_round7::ItemInteractionTooltipInput;
pub use c_tooltip_info_round7::ItemInteractionTooltipLine;
pub mod action_macros;
pub mod ammo_slot;
pub mod bag_placement;
pub mod c_artifact_ui;
#[cfg(feature = "aura-containers")]
pub mod c_aura_container_util;
pub mod c_azerite_empowered_item;
pub mod c_azerite_essence;
pub mod c_azerite_item;
pub mod c_challenge_mode;
pub mod c_color_overrides;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod c_crafting_orders;
pub mod c_cursor;
pub mod c_curve_util;
pub mod c_customer_order_favorites;
pub mod c_engraving;
pub mod c_game_rules;
pub mod c_garrison_currency;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_garrison_trade_skill;
pub mod c_intl;
pub mod c_item_interaction;
pub mod c_legendary_crafting;
pub mod c_loot;
pub mod c_loot_history;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_loot_journal;
pub mod c_mail;
pub mod c_merchant_frame;
#[cfg(modern_retail_api)]
pub mod c_obliterum;
pub mod c_paper_doll_info;
pub mod c_party_info;
pub mod c_player_interaction_manager;
pub mod c_player_inventory_visibility;
#[cfg(feature = "profession-spec-paths")]
pub mod c_prof_specs_get_children_for_path;
#[cfg(feature = "profession-spec-paths")]
pub mod c_prof_specs_path_queries;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_prof_specs_presentation;
pub mod c_prof_specs_reminders;
pub mod c_prof_specs_skill_lines;
pub mod c_prof_specs_tab_state;
pub mod c_pvp;
pub mod c_scrapping_machine;
pub mod c_sound;
pub mod c_spell;
pub mod c_texture;
pub mod c_tooltip_info_aura_instance;
pub mod c_tooltip_info_indexed_aura;
#[cfg(feature = "retail-12-0-5")]
pub mod c_tooltip_info_item_context;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_tooltip_info_pvp_talent;
pub mod c_tooltip_info_socketed_relic;
pub mod c_tooltip_info_totem;
pub mod c_tooltip_info_weekly;
pub mod c_trade_skill_cooldown;
pub mod c_trade_skill_crafting_ui;
pub mod c_trade_skill_favorites;
pub mod c_trade_skill_filter;
pub mod c_trade_skill_first_craft;
pub mod c_trade_skill_profession_info;
pub mod c_trade_skill_quality;
pub mod c_trade_skill_source;
pub mod c_transmog_sets;
pub mod c_ui_color;
pub mod charge_state;
pub mod class_catalog;
pub mod classic_bag_slots;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod classic_class_trainer;
#[cfg(classic_client_api)]
pub mod classic_loot_history;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod classic_professions;
pub mod container_inventory;
pub mod container_item_queries;
pub mod container_preferences;
pub mod container_purchase;
pub(crate) mod container_purchase_args;
pub mod container_quest;
pub mod container_socketing;
pub mod crafting_execution;
pub mod crafting_input;
pub(crate) mod crafting_order_lines;
pub mod crafting_plan;
pub mod crafting_reagents;
pub mod crafting_tables;
#[cfg(any(modern_retail_api, feature = "client-mists"))]
pub mod currency_list;
pub mod cursor_hold;
pub mod cursor_return;
pub mod engraving_inputs;
#[cfg(feature = "retail-12-0-5")]
pub mod equipment_set_command;
pub mod equipment_set_locks;
#[cfg(feature = "client-wowforever")]
pub mod forever_outfits;
pub mod forever_startup;
pub mod forever_talents;
pub(crate) mod gem_socketing;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod guild_bank_capability;
#[cfg(not(feature = "client-wrath"))]
pub mod guild_trade_skills;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub mod intl_native;
pub mod item_count;
pub mod item_descriptor;
pub mod item_location;
pub mod item_overlay;
pub mod item_quality_color;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod item_set_bonuses;
pub mod item_spell;
pub mod item_stats;
pub mod item_tooltip;
pub mod item_upgrade_eligibility;
pub mod item_upgrade_preview;
pub mod merchant_repair;
pub mod new_items;
pub mod numeric_formatter;
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub mod outfit_entry;
pub mod owned_stock;
#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
pub mod profession_catalog;
pub mod profession_spec_inputs;
pub mod quest_objectives;
pub mod quest_party_progress;
pub mod quest_readiness;
pub mod quest_special_item;
pub mod ranged_slot;
pub mod recipe_rank_tooltip;
pub mod reputation_model;
pub(crate) mod socket_types;
pub mod spell_overrides;
pub mod spell_tooltip;
pub mod spell_tooltip_cooldown;
pub mod talent_spell;
pub mod tooltip_data;
pub mod tooltip_getter_args;
#[cfg(feature = "retail-12-0-5")]
pub mod tooltip_item_context;
pub mod trainer_service;
pub mod trait_group_currency;
pub mod ui_widget_manager;
#[cfg(feature = "retail-12-0-5")]
pub use tooltip_item_context::ItemTooltipContext;
pub mod helpers;
pub mod number_argument;
pub mod weapon_enchants;
pub mod world_loot_object;
pub(crate) use helpers::ensure_namespace;
#[cfg(feature = "aura-containers")]
pub(crate) use helpers::ensure_namespace_table_field;
#[cfg(feature = "client-ptr")]
pub(crate) use helpers::ensure_secure_namespace;
pub(crate) use helpers::global_val;
#[cfg(all(feature = "aura-containers", not(modern_retail_api)))]
pub(crate) use helpers::mark_namespace_keys_removed;
pub(crate) use helpers::parse_numeric_string;
#[cfg(feature = "retail-12-0-5")]
pub(crate) use helpers::read_untainted_signed32_argument;
pub(crate) use helpers::set_global_val;
#[cfg(feature = "aura-containers")]
pub(crate) use helpers::set_namespace_member;

pub mod bank_reagents;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub mod classic_craft;
#[cfg(any(feature = "client-wrath", classic_client_api))]
pub mod classic_crafting;
#[cfg(any(feature = "client-wrath", classic_client_api))]
pub mod classic_inventory_candidates;
#[cfg(classic_client_api)]
pub mod classic_merchant;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod classic_profession_values;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod classic_trade_skill;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod classic_trade_skill_filters;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod classic_trainer;
pub mod companions;
pub mod container_legacy;
pub mod cursor_model;
pub mod cursor_presentation;
pub mod group_loot;
pub mod guild_bank_logs;
pub(crate) mod guild_bank_withdrawal;
#[cfg(feature = "interaction-dialogs")]
pub mod interaction_dialogs;
pub mod item_dialogs;
pub mod item_legacy;
pub mod legacy_auction;
#[cfg(modern_retail_api)]
pub mod loot_and_quest_notices;
#[cfg(not(feature = "client-wrath"))]
pub mod loot_and_trade_old_queries;
pub mod loot_method;
pub mod loot_specialization;
pub mod merchant_affordability;
pub mod merchant_buyback;
pub mod merchant_filter;
pub mod merchant_item_link;
pub mod merchant_offer_cost;
pub mod merchant_pickup;
pub mod merchant_purchases;
#[cfg(any(modern_retail_api, classic_client_api))]
pub mod merchant_repair;
mod merchant_requirements;
pub mod portraits;
#[cfg(modern_retail_api)]
pub mod profession_spell_selection;
pub mod protected_globals;
#[cfg(modern_retail_api)]
pub mod reward_packs;
pub mod spell_flyout_legacy;
pub mod stdlib_arguments;
pub mod texture_result;
pub mod totems;
pub mod trainer_services;
pub mod ui_widget_container;
pub mod wand_equipped;
#[cfg(feature = "client-wrath")]
pub mod wrath_auction_catalog;
#[cfg(feature = "client-wrath")]
pub mod wrath_containers;
#[cfg(feature = "client-wrath")]
pub mod wrath_globals;
pub mod wrath_guild_bank;
#[cfg(feature = "client-wrath")]
pub mod wrath_item_socketing;
pub mod wrath_relic_slot;
#[cfg(feature = "client-wrath")]
pub mod wrath_spellbook;
#[cfg(feature = "client-wrath")]
pub mod wrath_trade;
#[cfg(feature = "client-wrath")]
mod wrath_trade_skill_filters;

pub mod wrath_currency;

pub mod classic_bank;

pub mod inventory_candidates;

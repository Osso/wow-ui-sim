//! Data-only field modules moved out of c_api and lua_api::globals::real.

#[cfg(feature = "retail-12-0-5")]
pub mod action_count_info;
#[cfg(feature = "retail-12-0-5")]
pub mod aura_entry_ids;
pub mod calendar_day_event_record;
pub mod collection_name_search;
pub mod container_actions;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub mod encounter_timeline_model;
pub mod engraving_inputs;
pub mod loot_history_model;
pub mod major_factions_data;
pub mod perks_activities;
pub mod ping_burst;
pub mod private_aura_data;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub mod pvp_brawl;
pub mod pvp_fields;
pub mod recipe_rank_tooltip;
pub mod spell_tooltip;
pub mod tooltip_hyperlink_inputs;
#[cfg(feature = "retail-12-0-5")]
pub mod tooltip_item_context;
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub mod transmog_collection_types;
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub mod transmog_outfit_model;
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub mod transmog_outfit_pending_cost;
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub mod transmog_outfit_viewed_slot;
pub mod url_texture_inputs;
pub mod wrath_currency;

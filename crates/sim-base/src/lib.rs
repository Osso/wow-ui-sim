//! WoW UI Simulator
//!
//! A standalone environment for testing World of Warcraft addons outside the game.
//! Embeds Lua 5.1 and implements the WoW widget API.

#[cfg(test)]
include!("../../../tests/common/profile_fixtures.rs");
pub mod areas;
pub mod asset_resolver_config;
pub mod atlas;
pub(crate) use sim_data_profile::atlas_data;
mod base_attributes;
pub mod blizzard_ui_sync;
pub mod c_api;
pub mod casc_asset_fallback;
pub(crate) mod class_power;
pub mod client_profile;
pub mod forever_spell_data;
pub mod forever_spell_runtime;
mod fs_atomic;
pub use sim_data::currencies;
pub mod cvars;
pub mod dump;
pub mod edit_mode_store;
pub use sim_data::encounter_journal_data;
pub mod error;
pub mod event;
#[path = "render/font.rs"]
pub mod font;
pub use sim_data_profile::global_strings;
pub mod heirloom_upgrades;
pub mod item_effect_texts;
pub mod item_states;
pub mod item_use_data;
pub mod item_values;
pub mod items;
pub mod layout;
pub mod limited_listfile;
pub mod loader;
pub use sim_texture::logging;
pub mod lua_api;
pub use sim_lua_bridge as lua_bridge;
pub mod lua_errors;
mod macro_icon_catalog;
pub use sim_data::manifest_interface_data;
#[cfg(not(feature = "client-wrath"))]
pub mod client_map_tables;
pub mod map_art;
pub mod map_exploration;
pub mod paths;
pub mod quest_poi_blobs;
pub mod render;
pub mod saved_variables;
pub mod screen;
pub mod screenshot_output;
pub mod seen_choices;
pub mod server_time;
pub mod sound;
#[cfg(feature = "client-wowforever")]
pub use c_api::forever_talents::specializations;
#[cfg(feature = "retail-12-1-5")]
pub use sim_data::spec_display_spells;
#[cfg(not(feature = "client-wowforever"))]
pub use sim_data::specializations;
pub mod base_mana;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub mod class_spellbook;
pub mod combat_ratings;
pub mod friendships;
mod mount_capabilities;
pub mod player_power;
pub mod spell_amounts;
pub mod spell_auto_place;
pub mod spell_cast_rows;
pub mod spell_description_resolver;
pub mod spell_lookup;
pub mod spell_power;
pub mod spell_ranges;
pub mod spell_recovery;
pub mod spells;
pub mod texture;
pub mod toc;
#[cfg(feature = "client-wowforever")]
pub use c_api::forever_talents::catalog as traits;
#[cfg(not(feature = "client-wowforever"))]
pub use sim_data::traits;
#[cfg(not(client_ui_map_table))]
pub use sim_data::ui_maps;
pub mod spell_requirements;
pub mod use_requirements;
pub mod weapon_damage;
pub mod widget;
pub mod xml;

pub use error::{Error, Result};

pub use sim_widget::{BlendMode, LayoutRect};

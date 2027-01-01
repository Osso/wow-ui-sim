//! WoW UI Simulator
//!
//! A standalone environment for testing World of Warcraft addons outside the game.
//! Embeds Lua 5.1 and implements the WoW widget API.

#[cfg(test)]
include!("../../../tests/common/profile_fixtures.rs");
pub mod c_api;
pub mod client_profile;
pub mod error;
pub mod forever_spell_data;
pub mod forever_spell_runtime;
#[cfg(feature = "client-wowforever")]
mod forever_starter_spells;
pub use sim_data_profile::global_strings;
pub mod item_effect_texts;
pub mod item_values;
pub mod items;
pub mod layout;
pub mod loader;
pub use sim_texture::logging;
pub mod lua_api;
pub use sim_data::manifest_interface_data;
pub use sim_lua_bridge as lua_bridge;
pub mod render;
#[cfg(feature = "client-wowforever")]
pub use c_api::forever_talents::specializations;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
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
pub mod peaceful_spells;
pub mod player_power;
mod priority_auras;
pub mod spell_amounts;
pub mod spell_auto_place;
pub mod spell_cast_rows;
pub mod spell_cast_times;
pub mod spell_channel_times;
pub mod spell_description_resolver;
pub mod spell_descriptions;
pub mod spell_lookup;
pub mod spell_power;
pub mod spell_ranges;
pub mod spell_recovery;
pub mod spells;
#[cfg(feature = "client-wowforever")]
pub use c_api::forever_talents::catalog as traits;
#[cfg(not(feature = "client-wowforever"))]
pub use sim_data::traits;
pub mod spell_requirements;
pub mod weapon_damage;
pub mod widget;

pub use error::{Error, Result};

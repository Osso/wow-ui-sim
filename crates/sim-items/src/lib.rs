//! WoW UI Simulator
//!
//! A standalone environment for testing World of Warcraft addons outside the game.
//! Embeds Lua 5.1 and implements the WoW widget API.

#[cfg(test)]
include!("../../../tests/common/profile_fixtures.rs");
pub mod artifacts;
pub mod c_api;
pub mod client_profile;
pub use sim_data::encounter_journal_data;
pub mod error;
pub mod event;
pub use sim_data_profile::global_strings;
pub mod item_effect_texts;
pub mod item_use_data;
pub mod item_values;
pub mod items;
pub mod lua_api;
pub use sim_lua_bridge as lua_bridge;
pub mod recipe_products;
pub mod screen;
#[path = "../../../data/blizzard/shown_item_types.rs"]
mod shown_item_types;
#[cfg(feature = "client-wowforever")]
pub use c_api::forever_talents::specializations;
#[cfg(not(feature = "client-wowforever"))]
pub use sim_data::specializations;
pub mod spell_amounts;
pub mod spell_cast_rows;
pub mod spell_description_resolver;
pub mod spell_lookup;
pub mod spell_ranges;
pub mod spell_recovery;
pub mod spells;
#[cfg(feature = "client-wowforever")]
#[cfg(feature = "retail-12-1-5")]
pub use c_api::forever_talents::catalog as traits;
#[cfg(not(feature = "client-wowforever"))]
#[cfg(all(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    feature = "retail-12-1-5"
))]
pub use sim_data::traits;
pub mod socket_texts;
pub mod spell_requirements;
pub mod use_requirements;

pub use error::Result;

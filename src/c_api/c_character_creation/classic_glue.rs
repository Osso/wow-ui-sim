//! Glue-only character-creation members of the Classic screens (Mists, Era,
//! Anniversary) that `CharacterCreate_Shared.lua` calls.

pub(super) use sim_housing::c_api::c_character_creation::classic_glue::update_registration;
mod catalog;
mod events;

#[cfg(classic_client_api)]
#[cfg(not(feature = "client-wrath"))]
pub(crate) use catalog::race_faction_flags;
pub(crate) use events::LIST_EVENT;

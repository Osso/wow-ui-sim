//! Glue-only character-creation members of the Classic screens (Mists, Era,
//! Anniversary) that `CharacterCreate_Shared.lua` calls.

pub mod catalog;
pub mod events;
pub mod state;
pub mod submit;
pub(crate) use events::LIST_EVENT;
pub(crate) use state::ClassicCreation;

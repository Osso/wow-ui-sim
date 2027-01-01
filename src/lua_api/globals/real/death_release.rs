//! Spirit release, resurrect offers, area spirit healers and cemetery preference.
//! Retail/Forever PlayerScriptDocumentation blocks are byte-identical. Original
//! consumers: Blizzard_StaticPopup_Game DEATH / RESURRECT* / AREA_SPIRIT_HEAL dialogs,
//! Blizzard_Game EventImplementation (HandleResurrectRequest, area spirit healer
//! handlers) and Blizzard_SharedMapDataProviders SelectableGraveyardDataProvider.
//! Host inputs live in `inputs.rs`. Native timing and events are INFERRED (R9-6).

pub(crate) use sim_quests::lua_api::globals::real::death_release::register_all;
mod inputs;

pub(crate) use inputs::register_admin;

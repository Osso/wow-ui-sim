#[cfg(not(feature = "client-mists"))]
pub use sim_base::c_api::c_character_creation::classic_glue::catalog::CLASSES;
#[cfg(feature = "client-mists")]
pub use sim_base::c_api::c_character_creation::classic_glue::catalog::CLASSES;
pub(crate) use sim_base::c_api::c_character_creation::classic_glue::catalog::ClassRow;
#[cfg(not(feature = "client-mists"))]
pub use sim_base::c_api::c_character_creation::classic_glue::catalog::RACES;
#[cfg(feature = "client-mists")]
pub use sim_base::c_api::c_character_creation::classic_glue::catalog::RACES;
pub(crate) use sim_base::c_api::c_character_creation::classic_glue::catalog::RaceRow;
pub(crate) use sim_base::c_api::c_character_creation::classic_glue::catalog::race;
pub(crate) use sim_base::c_api::c_character_creation::classic_glue::catalog::race_by_name;
/// The race ID and its `FactionTemplate` flags.
#[cfg(classic_client_api)]
pub fn race_faction_flags(file_name: &str) -> Option<(i32, Option<u32>)> {
    race_by_name(file_name).map(|race| (race.id as i32, Some(race.faction_mask)))
}

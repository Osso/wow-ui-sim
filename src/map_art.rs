//! Map art: the client's own tables where they are pinned, else the shared catalog.

#[cfg(all(client_map_tables, not(feature = "client-wowforever")))]
pub use sim_base::map_art::get_map_art;
#[cfg(feature = "client-wowforever")]
pub use sim_base::map_art::get_map_art;
#[cfg(not(client_map_tables))]
pub use sim_base::map_art::get_map_art;
pub use sim_data::map_art::{MAP_ART_DB, MapArtInfo, MapArtLayer};

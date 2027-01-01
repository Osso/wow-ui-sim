use crate::encounter_journal_data as data;

pub mod loot;

/// The Encounter Journal entry of a map; the vanilla worlds have no journal.
///
/// Best guess (native UNKNOWN): several journal instances can share one game
/// map (Dire Maul wings, Stratholme gates); the lowest journal instance ID
/// wins. Rows with `map_id` 0 carry no game map and never match.
pub fn journal_instance_for_map(map_id: u32) -> Option<u32> {
    if crate::client_profile::ACTIVE.has_vanilla_world() {
        return None;
    }
    data::INSTANCES
        .iter()
        .filter(|row| map_id != 0 && row.map_id == map_id)
        .map(|row| row.id)
        .min()
}

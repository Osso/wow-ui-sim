//! Item rows of the active client. Its table decides which items exist and gives their values;
//! the detailed rows add only the fields that the table lacks.
//! See `docs/specs/client-item-tables.md`.

#[cfg(feature = "client-wowforever")]
use sim_base::items::FOREVER_ITEMS;
pub(crate) use sim_base::items::ItemKind;
pub(crate) use sim_base::items::PLAIN_LETTER_ID;
pub(crate) use sim_base::items::detailed_item_kind;
pub use sim_base::items::get_item;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use sim_data::items::ITEM_DB;
pub use sim_data::items::ItemInfo;
use sim_data_profile::item_table::client_table;

/// IDs of the detailed rows only. An ID can have no row on this client.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn catalog_ids() -> impl Iterator<Item = u32> {
    let ids = ITEM_DB
        .keys()
        .copied()
        .chain(sim_data::profession_item_overrides::item_ids());
    #[cfg(feature = "client-wowforever")]
    let ids = ids.chain(FOREVER_ITEMS.keys().copied());
    ids.chain(std::iter::once(PLAIN_LETTER_ID))
}

/// The item set of an item, 0 without one.
pub fn item_set(id: u32) -> u32 {
    let row = client_table().row(id);
    row.map_or(0, |row| u32::from(row.item_set))
}

pub mod c_equipment_set;
#[cfg(feature = "garrison-host-inputs")]
pub(crate) use c_equipment_set::ChangedSlots;
#[cfg(feature = "garrison-host-inputs")]
pub(crate) use c_equipment_set::publish_changes;
pub mod c_item;
pub mod helpers;
pub(crate) use c_item::item_link_for_id;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub(crate) use c_item::item_link_with_fields;

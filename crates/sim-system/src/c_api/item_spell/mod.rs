pub mod c_container;
pub mod item_equip;

#[cfg(feature = "client-wrath")]
pub(crate) use c_container::c_container_get_bag_name;

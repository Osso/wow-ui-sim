pub mod c_item;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use c_item::parse_item_id_key;

pub mod link;

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use link::parse_bounded_item_link;

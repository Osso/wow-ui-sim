//! WM97: selected descriptors are distinct from parsed link/request fields.
//! Native evidence: 70688; catalog and bonus records: pinned 70391.

pub use sim_base::c_api::item_descriptor::{ItemDescriptor, detailed_level};
pub mod bonus;
pub mod link;
pub mod relic;
pub mod tables;

pub(crate) use link::parse_bounded_item_link;
pub use link::{ParsedItemLink, parse_item_link};
pub use relic::RelicMetadata;
pub use relic::RelicSlotType;
pub use relic::instance_socket_extra;

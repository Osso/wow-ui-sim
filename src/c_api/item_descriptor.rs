pub(crate) use plain::plain_level;
pub use sim_base::c_api::item_descriptor::ItemBonusContext;
pub use sim_base::c_api::item_descriptor::ItemDescriptor;
pub use sim_base::c_api::item_descriptor::ItemModifier;
mod link;
mod plain;
mod relic;

pub(crate) use link::parse_bounded_item_link;
pub use link::{ParsedItemLink, parse_item_link};
pub use relic::{RelicMetadata, RelicSlotType, instance_socket_extra, relic_metadata};

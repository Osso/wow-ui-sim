pub use sim_base::c_api::item_descriptor::link::ParsedItemLink;
pub(crate) use sim_base::c_api::item_descriptor::link::parse_bounded_item_link;
use sim_base::c_api::item_descriptor::link::parse_payload;
/// Parse the first `item:` link and keep the descriptor's stored bonus/modifier order.
pub fn parse_item_link(text: &str) -> Option<ParsedItemLink> {
    let payload = text.get(text.find("item:")? + 5..)?;
    parse_payload(payload, None)
}

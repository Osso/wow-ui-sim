#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub(crate) use sim_base::c_api::item_descriptor::link::parse_bounded_item_link;

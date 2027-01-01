pub(crate) use sim_base::c_api::item_spell::c_item::item_link_for_id;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub(crate) use sim_base::c_api::item_spell::c_item::item_link_with_fields;

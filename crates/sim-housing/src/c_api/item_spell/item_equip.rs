#[cfg(all(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    modern_retail_api
))]
pub(crate) use sim_base::c_api::item_spell::item_equip::ensure_identity;

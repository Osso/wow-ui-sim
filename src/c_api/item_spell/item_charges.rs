#[cfg(all(any(feature = "client-era", feature = "client-anniversary"), test))]
pub(crate) use sim_base::c_api::item_spell::item_charges::full_charges;

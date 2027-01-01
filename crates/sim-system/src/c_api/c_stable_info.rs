#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
pub(crate) use sim_base::c_api::c_stable_info::close_pet_stables;

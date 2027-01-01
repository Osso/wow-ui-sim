#[cfg(any(feature = "client-ptr", not(feature = "client-wrath")))]
pub(crate) use sim_base::c_api::crafting_input::integer;
pub(crate) use sim_base::c_api::crafting_input::read_array;

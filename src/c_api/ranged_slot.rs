pub use sim_base::c_api::ranged_slot::RangedSlotState;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_items::c_api::ranged_slot::register;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_items::c_api::ranged_slot::register_admin;

//! The spell flyout catalog that the host supplies, with the count and the ID by index.

#[cfg(ptr_forever_api)]
use sim_combat::c_api::c_flyout::flyout_id;
#[cfg(ptr_forever_api)]
use sim_combat::c_api::c_flyout::num_flyouts;
pub(crate) use sim_combat::c_api::c_flyout::register_admin;
pub(super) use sim_combat::c_api::c_flyout::register_globals;
#[cfg(ptr_forever_api)]
pub(super) mod structured;

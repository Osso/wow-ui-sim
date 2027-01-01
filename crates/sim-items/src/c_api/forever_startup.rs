//! Host-supplied startup inputs. These are simulator fixtures, not native defaults.

pub use sim_base::c_api::forever_startup::PurchasableBankTab;
pub use sim_base::c_api::forever_startup::StartupInputs;
use sim_base::c_api::forever_startup::read_bank_type;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_base::c_api::forever_startup::read_current_cvar;
pub mod bank_access;

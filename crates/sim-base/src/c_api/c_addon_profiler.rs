//! C_AddOnProfiler: per-addon and application performance metrics.

#[cfg(not(feature = "client-wrath"))]
pub mod measured_call;
#[cfg(not(feature = "client-wrath"))]
pub use measured_call::MeasuredCall;

pub fn uses_wall_clock_samples() -> bool {
    use crate::client_profile::ACTIVE;
    ACTIVE.shares_retail_12_api()
}

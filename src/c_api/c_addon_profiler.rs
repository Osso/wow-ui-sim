//! C_AddOnProfiler: per-addon and application performance metrics.

pub use sim_loading::c_api::c_addon_profiler::register_c_addon_profiler;
#[cfg(not(feature = "client-wrath"))]
mod measured_call;
#[cfg(not(feature = "client-wrath"))]
pub use measured_call::MeasuredCall;

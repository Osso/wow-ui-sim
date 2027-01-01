#[cfg(not(feature = "client-wrath"))]
pub use sim_base::c_api::video_window::GxAdapterInfoDetails;
pub(crate) use sim_system::c_api::video_window::register;

#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    feature = "garrison-host-inputs"
))]
pub(crate) use sim_base::server_time::server_time_seconds;

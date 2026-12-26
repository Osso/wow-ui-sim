//! The simulated server clock. It has no Lua dependency.

/// The server time, in Unix seconds. The only source of it.
pub(crate) fn server_time_seconds() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs_f64())
        .unwrap_or(0.0)
}

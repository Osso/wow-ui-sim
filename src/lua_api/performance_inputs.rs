//! INFERRED explicit profiling snapshots, zero by default.

#[derive(Default)]
pub struct PerformanceInputs {
    /// INFERRED milliseconds and cumulative call count; zero default.
    pub event_time: f64,
    pub event_count: f64,
    pub function_time: f64,
    pub function_count: f64,
    pub script_usage: f64,
    /// Explicit snapshots, separately keyed by inclusion of child frames.
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    pub frame_usage: std::collections::HashMap<(u64, bool), (f64, f64)>,
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    pub download_percentage: Option<f64>,
    /// INFERRED supplied file and background-loader status, not host IO.
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    pub file_streaming_status: u32,
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    pub background_loading_status: u32,
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    pub movie_downloads: std::collections::HashMap<i32, MovieDownloadProgress>,
    /// Movie records map movie IDs to file IDs, independent of transfer progress.
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    pub movie_file_ids: std::collections::HashMap<i32, u32>,
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    pub local_movie_files: std::collections::HashSet<u32>,
    #[cfg(any(
        all(feature = "client-retail", feature = "retail-12-1-5"),
        feature = "client-wowforever"
    ))]
    pub(crate) ip_types: Option<crate::c_api::performance_bar::PerformanceProtocolTypes>,
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[derive(Clone, Copy, Debug, Default)]
pub struct MovieDownloadProgress {
    pub in_progress: bool,
    pub downloaded: f64,
    pub total: f64,
}

/// INFERRED configuration only. Host camera snapshots do not render a 3D world.
#[derive(Debug, Default)]
pub struct NamePlateConfiguration {
    pub size: [f64; 2],
    pub behind_camera: std::collections::HashSet<String>,
    pub simplified: std::collections::HashSet<String>,
}

#[cfg(feature = "nameplate-hit-test-insets")]
pub(crate) use hit_test::NamePlateHitTestInsets;

#[cfg(feature = "nameplate-hit-test-insets")]
pub mod hit_test {
    /// Official NamePlateType keys index independent configuration tuples.
    #[derive(Debug, Default)]
    pub struct NamePlateHitTestInsets {
        // Inferred empty default, not a native-observed initial configuration.
        pub by_type: [[f32; 4]; 2],
    }
}

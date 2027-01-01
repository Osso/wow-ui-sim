#[cfg(not(feature = "client-wrath"))]
#[derive(Clone, Debug)]
pub struct GxAdapterInfoDetails {
    pub name: String,
    pub is_low_power: bool,
    pub is_external: bool,
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) fn default_gx_adapter_info() -> Vec<GxAdapterInfoDetails> {
    vec![GxAdapterInfoDetails {
        // INFERRED R88bx: use a descriptive simulator host adapter until aso
        // provides evidence for live wgpu adapter naming and classification.
        name: "Simulator Graphics Adapter".to_owned(),
        is_low_power: false,
        is_external: false,
    }]
}

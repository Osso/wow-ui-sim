#[derive(Clone, Debug, Default)]
pub struct InspectModeState {
    pub active: bool,
    /// Decor GUID under the cursor; only reported while inspect mode is active.
    pub hovered_decor_guid: Option<String>,
}

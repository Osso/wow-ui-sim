/// One `PlaySoundParams` request as passed by Lua (SoundDocumentation.lua).
#[derive(Clone, Debug, PartialEq)]
pub struct PlaySoundRequest {
    pub sound_kit_id: u32,
    /// `UISoundSubType` channel name; `None` selects the documented default.
    pub ui_sound_sub_type: Option<String>,
    pub force_no_duplicates: bool,
    pub run_finish_callback: bool,
    pub override_priority: Option<f64>,
    /// Linear 0..1 volume scale applied to this one sound.
    pub volume_override: Option<f64>,
}

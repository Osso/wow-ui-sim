/// INFERRED explicit availability and severity sound inputs. Zero means no sound.
#[derive(Debug, Default)]
pub struct WarningSettings {
    pub available: bool,
    /// INFERRED: unconfigured visibility and custom-sound settings are false.
    pub warnings_shown: bool,
    pub play_custom_sounds_when_hidden: bool,
    pub sound_kits: [u32; 3],
}

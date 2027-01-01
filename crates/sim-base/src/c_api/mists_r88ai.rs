/// `Enum.CombatAudioAlertSpecSetting.MaxValue`.
pub const MAX_SETTING: u8 = 8;
const SETTING_COUNT: usize = MAX_SETTING as usize + 1;
/// Four specialization slots plus the fallback slot.
pub const SLOT_COUNT: usize = 5;
/// Loaded value for an absent list position, in `Enum.CombatAudioAlertSpecSetting` order.
const ABSENT_VALUES: [i32; SETTING_COUNT] = [0, 1, 0, 100, 0, 1, 0, 100, 1];
/// In-memory per-setting spec lists. Every registered CVar default is empty,
/// so each loaded position holds its absent value.
#[derive(Clone, Debug)]
pub struct CombatAudioSpecSettings(pub [[i32; SLOT_COUNT]; SETTING_COUNT]);

impl Default for CombatAudioSpecSettings {
    fn default() -> Self {
        Self(ABSENT_VALUES.map(|value| [value; SLOT_COUNT]))
    }
}

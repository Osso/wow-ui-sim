#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SoundDrivers {
    pub game_output: Vec<String>,
    pub game_input: Vec<String>,
    pub chat_output: Vec<String>,
    pub chat_input: Vec<String>,
}

impl Default for SoundDrivers {
    fn default() -> Self {
        Self {
            game_output: vec!["Silent Output Device".into()],
            game_input: vec!["Silent Input Device".into()],
            chat_output: vec!["Silent Voice Output Device".into()],
            chat_input: vec!["Silent Voice Input Device".into()],
        }
    }
}

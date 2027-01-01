/// VERIFIED (clean-room request 141, Forever): the omitted release type is 1.
pub const DEFAULT_RELEASE_TYPE: u32 = 1;

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExpansionDisplayRecord {
    pub expansion_level: u32,
    #[serde(default = "default_release_type")]
    pub release_type: u32,
    pub info: ExpansionDisplayInfo,
}

fn default_release_type() -> u32 {
    DEFAULT_RELEASE_TYPE
}

#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExpansionDisplayInfo {
    logo: u32,
    banner: String,
    features: Vec<ExpansionDisplayFeature>,
    #[serde(rename = "highResBackgroundID")]
    high_res_background_id: u32,
    #[serde(rename = "lowResBackgroundID")]
    low_res_background_id: u32,
    texture_kit: String,
    glue_ambiance_sound_kit: Option<u32>,
    glue_music_sound_kit: Option<u32>,
    glue_credits_sound_kit: Option<u32>,
}

#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExpansionDisplayFeature {
    icon: u32,
    text: String,
}

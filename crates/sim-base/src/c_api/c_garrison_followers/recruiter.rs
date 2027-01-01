/// What the server told the client when the recruiter opened.
#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct Recruiter {
    pub can_generate: bool,
    pub can_set_preference: bool,
    pub preference: Preference,
    pub recruits: Vec<Recruit>,
}

/// 0 stands for no choice.
#[derive(Clone, Copy, Debug, Default, serde::Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Preference {
    #[serde(rename = "mechanicTypeID")]
    pub mechanic: u32,
    #[serde(rename = "traitID")]
    pub trait_id: u32,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recruit {
    #[serde(rename = "garrFollowerID")]
    pub follower_id: u32,
    #[serde(rename = "abilityIDs")]
    pub abilities: Vec<u32>,
}

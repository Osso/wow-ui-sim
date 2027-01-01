#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Completion {
    pub name: String,
    pub type_id: u32,
    pub subtype_id: u32,
    pub icon: u32,
    pub money_base: u32,
    pub money_var: u32,
    pub experience_base: u32,
    pub experience_var: u32,
    pub num_strangers: u32,
    pub rewards: Vec<Reward>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Reward {
    pub texture: u32,
    pub quantity: u32,
    pub is_bonus: bool,
    pub bonus_quantity: u32,
    pub name: String,
    pub quality: u32,
    pub id: u32,
    pub object_type: String,
    pub link: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LfgRoleCheck {
    pub slots: i32,
    pub members: i32,
    pub category: i32,
    pub lfg_id: i32,
    pub is_battleground: bool,
    pub activity_id: Option<u32>,
    pub max_level: Option<u32>,
    pub is_level_reduced: bool,
    pub available_roles: u8,
    pub alert_roles: u8,
    pub slot_dungeons: Vec<[u32; 3]>,
    pub battleground_name: Option<String>,
    pub invite_restrictions: std::collections::BTreeMap<u32, Vec<u32>>,
}

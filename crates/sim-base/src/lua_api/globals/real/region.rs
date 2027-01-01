#[derive(Clone, Debug, PartialEq)]
pub struct RegionInfo {
    pub id: i32,
    pub name: String,
}

impl Default for RegionInfo {
    fn default() -> Self {
        Self {
            id: 1,
            name: "US".to_string(),
        }
    }
}

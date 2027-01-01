#[derive(Debug, Default)]
pub struct Targeting {
    pub filter: Option<u32>,
    pub active: bool,
    pub selected: bool,
}

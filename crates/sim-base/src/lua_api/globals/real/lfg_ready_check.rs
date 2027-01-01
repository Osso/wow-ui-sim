#[derive(Debug, Default)]
pub struct LfgReadyCheck {
    pub active: bool,
    pub battleground_names: Vec<Option<String>>,
    pub response: Option<bool>,
}

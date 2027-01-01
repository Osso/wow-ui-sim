#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Session {
    pub active: bool,
    pub experience: u32,
    pub cold_swap: bool,
    pub session_active: Option<bool>,
}

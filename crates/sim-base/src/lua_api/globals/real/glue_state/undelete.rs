#[derive(Clone, Copy, Debug, Default)]
pub struct UndeleteStatus {
    pub enabled: bool,
    pub on_cooldown: bool,
    pub cooldown: u32,
    pub remaining: u32,
}

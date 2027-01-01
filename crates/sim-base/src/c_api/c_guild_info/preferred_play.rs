#[derive(Debug, Default, Clone, Copy)]
pub struct PreferredPlay {
    pub loaded: bool,
    pub locale: u32,
    pub datacenter: u32,
    pub locale_changed: u32,
    pub datacenter_changed: u32,
    pub cooldown_days: u32,
    // Enum values are not published in the pinned docs; only the host supplies this.
    pub status: Option<u32>,
}

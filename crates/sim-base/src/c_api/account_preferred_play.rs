#[derive(Debug, Default)]
pub struct AccountPreferredPlay {
    /// The client can send requests. Without it the calls answer `false`.
    pub ready: bool,
    pub settings: Settings,
    /// Language and data center ids of the sent changes.
    pub sent_changes: Vec<(u32, u32)>,
}

/// The cached reply of the server.
#[derive(Debug, Default, Clone, Copy)]
pub struct Settings {
    pub loaded: bool,
    pub locale: u32,
    pub datacenter: u32,
    pub locale_changed: f64,
    pub datacenter_changed: f64,
    pub cooldown_days: u32,
}

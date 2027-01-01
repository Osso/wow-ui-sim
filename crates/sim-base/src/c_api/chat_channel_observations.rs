use std::collections::HashMap;

#[derive(Debug, Default, Clone)]
pub struct ChannelObservations {
    pub server_rulesets: HashMap<u32, i32>,
    pub local_rulesets: HashMap<String, i32>,
    pub shortcuts: HashMap<u32, String>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub general_channel_id: Option<u32>,
}

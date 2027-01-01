use crate::lua_api::sim_substates::GossipOption;
use std::collections::HashMap;

#[derive(Debug, Default, Clone)]
pub struct GossipOptionActions {
    pub refresh_reply: Option<Vec<GossipOption>>,
    pub confirmations: HashMap<u32, GossipOptionConfirmation>,
    pub requests: Vec<GossipOptionRequest>,
}

impl GossipOptionActions {
    pub fn reset_dialog(&mut self) {
        self.refresh_reply = None;
        self.confirmations.clear();
    }
}

#[derive(Debug, Clone)]
pub struct GossipOptionConfirmation {
    pub text: String,
    pub cost: u32,
}

#[derive(Debug, Clone)]
pub enum GossipOptionRequest {
    Refresh,
    Select {
        option_id: u32,
        text: Option<String>,
        confirmed: Option<bool>,
    },
}

use serde_json::{Map, Value};

#[derive(Clone, Debug, PartialEq)]
pub struct SocialQueueState {
    pub groups: Vec<Value>,
    pub config: Value,
    pub system_enabled: bool,
    pub system_supported: bool,
}

impl Default for SocialQueueState {
    fn default() -> Self {
        Self {
            groups: Vec::new(),
            config: Value::Object(Map::new()),
            system_enabled: false,
            system_supported: false,
        }
    }
}

//! Supplied records for the original event toast manager and its level-up links.

use serde::Deserialize;
use serde_json::Value;
use std::collections::{HashMap, VecDeque};

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ToastSnapshot {
    pub queue: VecDeque<Value>,
    pub levels: HashMap<i32, Vec<Value>>,
}

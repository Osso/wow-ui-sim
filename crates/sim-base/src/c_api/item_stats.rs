//! `GetItemStats` and `GetItemStatDelta`: the stats that a host supplied for a link, or those of the client.

use std::collections::HashMap;

#[derive(Default)]
pub struct ItemStatsState {
    pub by_link: HashMap<String, HashMap<String, f64>>,
}

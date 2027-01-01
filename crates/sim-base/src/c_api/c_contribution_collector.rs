//! INFERRED (R88cx): contribution collector queries expose host-supplied map records.

use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct ContributionCollectorState {
    pub collectors: Vec<Collector>,
    pub contributions: HashMap<u32, Contribution>,
    pub active_contributions: Vec<u32>,
    pub last_contribution_request: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct Collector {
    pub map_id: i32,
    pub area_poi_id: u32,
    pub creature_id: u32,
    pub name: String,
    pub atlas_name: String,
    pub x: f64,
    pub y: f64,
    pub contribution_ids: Vec<u32>,
}

#[derive(Clone, Debug)]
pub struct Contribution {
    pub name: String,
    pub state: i32,
    pub amount: f64,
    pub next_state_time: Option<f64>,
    pub start_time: f64,
    pub details: ContributionDetails,
    pub appearance: Option<Appearance>,
}

#[derive(Clone, Debug)]
pub struct ContributionDetails {
    pub description: String,
    pub result: i32,
    pub order_index: i32,
    pub active: bool,
    pub required_currency: Option<(i32, f64)>,
    pub required_item: Option<(i32, i32)>,
    pub reward_quest_id: i32,
    pub atlases: Vec<String>,
    pub buffs: Vec<u32>,
}

#[derive(Clone, Debug)]
pub struct Appearance {
    pub state_name: String,
    pub color: [f64; 4],
    pub tooltip_line: String,
    pub use_time_remaining: bool,
    pub status_bar_atlas: String,
    pub border_atlas: String,
    pub banner_atlas: String,
}

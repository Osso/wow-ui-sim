//! Host observations for the original World Map providers and task tooltip.

pub mod invasion;
pub mod quest_line;

use serde::Deserialize;
use std::collections::{HashMap, HashSet};

use super::c_area_poi_info::AreaPoiInfo;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct QuestMapSnapshot {
    pub offers: Vec<quest_line::QuestLineOffer>,
    pub lines: HashMap<i32, quest_line::QuestLine>,
    pub races: HashMap<i32, Vec<RacePoi>>,
    pub threat_maps: Vec<i32>,
    pub threat_quests: Vec<i32>,
    pub bounty_displays: HashMap<i32, BountyDisplay>,
    pub invasions: HashMap<i32, i32>,
    pub invasion_details: HashMap<i32, invasion::InvasionDetails>,
    pub bounty_criteria: HashMap<i32, HashSet<i32>>,
    #[serde(skip)]
    pub loaded_offer_maps: HashSet<i32>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BountyDisplay {
    pub location: i32,
    pub lock_quest_id: i32,
    pub set_id: i32,
    pub is_activity_set: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RacePoi {
    pub id: i32,
    name: String,
    x: f64,
    y: f64,
    atlas: String,
}

impl QuestMapSnapshot {
    pub fn race_poi(&self, map: Option<i32>, id: i32) -> Option<AreaPoiInfo> {
        let (map_id, race) = if let Some(map_id) = map {
            (
                map_id,
                self.races.get(&map_id)?.iter().find(|race| race.id == id)?,
            )
        } else {
            self.races.iter().find_map(|(&map, races)| {
                races
                    .iter()
                    .find(|race| race.id == id)
                    .map(|race| (map, race))
            })?
        };
        Some(race.as_poi(map_id))
    }
}

impl RacePoi {
    pub fn valid(&self) -> bool {
        self.id > 0 && valid_position(self.x, self.y)
    }

    fn as_poi(&self, map_id: i32) -> AreaPoiInfo {
        AreaPoiInfo {
            area_poi_id: self.id,
            name: self.name.clone(),
            ui_map_id: Some(map_id),
            position: (self.x, self.y),
            atlas_name: Some(self.atlas.clone()),
            description: None,
            faction_id: None,
            icon_widget_set: None,
            linked_ui_map_id: None,
            is_current_event: false,
            should_glow: false,
            is_suppressible: false,
            is_locked: false,
            seconds_left: None,
        }
    }
}

fn valid_position(x: f64, y: f64) -> bool {
    (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y)
}

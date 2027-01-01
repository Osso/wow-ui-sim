//! INFERRED (R88dg pending): host-supplied mission records for Retail/Forever consumers.

pub mod threats;

use crate::c_api::garrison_values::duration_text;
use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct GarrisonMissionLists {
    pub missions: Vec<GarrisonMission>,
    pub threat_inputs: threats::ThreatInputs,
    pub combat_ally_missions: HashMap<u32, u32>,
    pub follower_quality_tables: HashMap<u32, Vec<(u32, f64)>>,
    /// INFERRED (R88do, native evidence pending): supplied NPC interaction state.
    pub at_garrison_mission_npc: bool,
    pub visit_available: bool,
    pub using_party_garrison: bool,
    /// INFERRED (R88dr, native evidence pending): explicit map-tab visibility state.
    pub should_show_map_tab: Option<bool>,
}

#[derive(Clone, Debug)]
pub struct GarrisonMission {
    pub mission_id: u32,
    pub name: String,
    pub follower_type_id: u32,
    pub max_followers: Option<u32>,
    pub instance_id: Option<u32>,
    pub level: u32,
    pub duration_seconds: f64,
    pub duration: String,
    pub time_left: String,
    pub xp: f64,
    pub can_be_completed: bool,
    pub rewards: Vec<GarrisonMissionReward>,
    pub in_progress: bool,
    pub completed: bool,
    pub encounter_icon_info: Option<GarrisonMissionEncounterIconInfo>,
    /// Server time of the start; without it the supplied texts and flags count.
    pub started_at: Option<i64>,
    /// The chance at the start.
    pub success_chance: Option<u32>,
}

impl GarrisonMissionLists {
    pub fn mission(&self, id: u32) -> Option<&GarrisonMission> {
        self.missions
            .iter()
            .find(|mission| mission.mission_id == id)
    }

    pub fn mission_mut(&mut self, id: u32) -> Option<&mut GarrisonMission> {
        let mut missions = self.missions.iter_mut();
        missions.find(|mission| mission.mission_id == id)
    }
}

impl GarrisonMission {
    pub fn is_offered(&self) -> bool {
        !self.in_progress && !self.completed
    }

    /// The whole time when no start is known; zero for a completed mission.
    pub fn seconds_left(&self, now: i64) -> i64 {
        let duration = self.duration_seconds as i64;
        match self.started_at {
            _ if self.completed => 0,
            Some(start) => (start + duration - now).max(0),
            None => duration,
        }
    }

    /// Completed, or started with no time left.
    pub fn is_over(&self, now: i64) -> bool {
        self.completed || (self.in_progress && self.seconds_left(now) == 0)
    }

    pub fn time_left_text(&self, now: i64) -> String {
        match self.started_at {
            Some(_) => duration_text(self.seconds_left(now)),
            None => self.time_left.clone(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct GarrisonMissionEncounterIconInfo {
    pub portrait_file_data_id: u32,
    pub mission_scalar: f64,
    pub is_elite: bool,
    pub is_rare: bool,
}

#[derive(Clone, Debug)]
pub struct GarrisonMissionReward {
    pub item_id: Option<u32>,
    pub currency_id: Option<u32>,
    pub quantity: Option<u32>,
    pub title: Option<String>,
}

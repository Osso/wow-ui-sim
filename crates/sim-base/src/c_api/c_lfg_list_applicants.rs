use serde::Deserialize;
use std::collections::BTreeMap;

use super::c_lfg_list_search::DungeonScore;
use super::c_lfg_list_search::PvpRating;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Applicant {
    #[serde(rename = "applicantID")]
    pub applicant_id: u32,
    pub application_status: String,
    pub pending_application_status: Option<String>,
    pub is_new: bool,
    pub comment: String,
    #[serde(rename = "displayOrderID")]
    pub display_order_id: u32,
    pub members: Vec<ApplicantMember>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ApplicantMember {
    pub name: Option<String>,
    pub class: Option<String>,
    pub localized_class: Option<String>,
    pub level: u32,
    pub item_level: f64,
    pub honor_level: u32,
    pub tank: bool,
    pub healer: bool,
    pub damage: bool,
    pub assigned_role: String,
    pub relationship: Option<String>,
    pub dungeon_score: f64,
    pub pvp_item_level: f64,
    pub faction_group: Option<u32>,
    #[serde(rename = "raceID")]
    pub race_id: u32,
    #[serde(rename = "specID")]
    pub spec_id: u32,
    pub is_leaver: bool,
    pub stats: BTreeMap<u32, f64>,
    pub best_dungeon_score: Option<DungeonScore>,
    pub dungeon_scores: BTreeMap<u32, DungeonScore>,
    pub pvp_ratings: BTreeMap<u32, PvpRating>,
}

use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

const REQUEST_INTERVAL: Duration = Duration::from_millis(5000);

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Team {
    pub name: String,
    pub size: u32,
    pub rating: i32,
    pub rating_new: i32,
    #[serde(rename = "ratingMMR")]
    pub rating_mmr: i32,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Score {
    pub name: String,
    pub guid: String,
    pub killing_blows: u32,
    pub honorable_kills: u32,
    pub deaths: u32,
    pub honor_gained: u32,
    /// Rank of the old honor system, for `GetPVPRankInfo`; the classic clients only.
    #[serde(skip_serializing)]
    pub rank: u32,
    #[serde(skip_serializing)]
    pub contribution_points: u32,
    pub faction: u32,
    pub race_name: String,
    gender: u32,
    pub class_name: String,
    pub class_token: String,
    pub damage_done: u64,
    pub healing_done: u64,
    pub rating: i32,
    pub rating_change: i32,
    #[serde(rename = "prematchMMR")]
    pub prematch_mmr: i32,
    mmr_change: i32,
    #[serde(rename = "postmatchMMR")]
    postmatch_mmr: i32,
    talent_spec: String,
    pub honor_level: u32,
    role_assigned: u32,
    stats: Vec<Stat>,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct Stat {
    #[serde(rename = "pvpStatID")]
    pvp_stat_id: u32,
    pvp_stat_value: f64,
    order_index: u32,
    name: String,
    tooltip: String,
    icon_name: String,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct StatColumn {
    #[serde(rename = "pvpStatID")]
    pub pvp_stat_id: u32,
    #[serde(rename = "columnHeaderID")]
    column_header_id: u32,
    order_index: u32,
    pub name: String,
    tooltip_title: String,
    pub tooltip: String,
    /// Start of a texture path; the classic window adds the faction index.
    #[serde(skip_serializing)]
    pub icon: String,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct PersonalRatedInfo {
    personal_rating: u32,
    best_season_rating: u32,
    best_weekly_rating: u32,
    season_played: u32,
    season_won: u32,
    weekly_played: u32,
    weekly_won: u32,
    last_weeks_best_rating: u32,
    has_won_bracket_today: bool,
    tier: u32,
    ranking: Option<u32>,
    rounds_season_played: u32,
    rounds_season_won: u32,
    rounds_weekly_played: u32,
    rounds_weekly_won: u32,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Scoreboard {
    pub stage: u32,
    pub rated_deserter_penalty: bool,
    pub teams: [Team; 2],
    pub scores: Vec<Score>,
    pub stat_columns: Vec<StatColumn>,
    pub show_honorable_kills: bool,
    pub show_deaths: bool,
    pub affects_rating: bool,
    pub solo_rbg: bool,
    pub arena_skirmish: bool,
    pub arena_faction: Option<u32>,
    pub personal_rated_info: Option<PersonalRatedInfo>,
    #[serde(skip)]
    pub faction: Option<u32>,
    #[serde(skip)]
    pub last_request: Option<Instant>,
    /// The client has the scores of the finished match and asks no more.
    #[serde(skip)]
    pub has_final_scores: bool,
    #[serde(skip)]
    pub sort: Vec<(String, bool)>,
}

impl Scoreboard {
    pub fn is_complete(&self) -> bool {
        self.stage == 5 // PvPMatchState.Complete (R88h174)
    }

    /// Whether the server answers a request made `now`. Without a match its answer is UNKNOWN.
    pub fn accept_request(&mut self, now: Instant) -> bool {
        let too_early = self
            .last_request
            .is_some_and(|last| now.saturating_duration_since(last) < REQUEST_INTERVAL);
        if self.stage == 0 || self.has_final_scores || too_early {
            return false;
        }
        self.last_request = Some(now);
        self.has_final_scores = self.is_complete();
        true
    }

    /// Outside the match the client asks for scores again.
    pub fn leave_match(&mut self) {
        self.has_final_scores = false;
    }

    pub fn visible_scores(&self) -> impl Iterator<Item = &Score> {
        self.scores
            .iter()
            .filter(|row| self.faction.is_none_or(|team| team == row.faction))
    }
}

impl Score {
    pub fn stat_value(&self, column: &StatColumn) -> f64 {
        self.stats
            .iter()
            .find(|stat| stat.pvp_stat_id == column.pvp_stat_id)
            .map_or(0.0, |stat| stat.pvp_stat_value)
    }
}

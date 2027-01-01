pub mod history;
mod match_readings;
pub mod settings;

#[derive(Debug, Default)]
pub struct CommentatorMatch {
    pub history: history::History,
    pub readings: match_readings::MatchReadings,
    pub settings: settings::Settings,
    pub teams_swapped: bool,
}

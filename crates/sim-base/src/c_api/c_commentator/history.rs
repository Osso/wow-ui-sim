use serde::Serialize;

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct History {
    pub series: Vec<Series>,
    pub team_directory: Vec<DirectoryEntry>,
    pub override_name_directory: Vec<NameEntry>,
}

#[derive(Debug, Serialize, Clone)]
pub struct Series {
    pub teams: [Team; 2],
}

#[derive(Debug, Serialize, Clone)]
pub struct Team {
    pub name: String,
    pub score: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectoryEntry {
    pub player_name: String,
    pub team_name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NameEntry {
    pub original_name: String,
    pub new_name: String,
}

impl History {
    pub fn series_for(&mut self, first: String, second: String) -> &mut Series {
        let index = self.series.iter().position(|series| {
            let [left, right] = &series.teams;
            (left.name == first && right.name == second)
                || (left.name == second && right.name == first)
        });
        if let Some(index) = index {
            return &mut self.series[index];
        }
        self.series.push(Series {
            teams: [first, second].map(|name| Team { name, score: 0.0 }),
        });
        self.series.last_mut().expect("inserted series")
    }
}

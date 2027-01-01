use rilua::Val;

#[derive(Clone, Debug, Default)]
pub struct HouseFinderState {
    pub neighborhoods: Vec<HouseFinderNeighborhood>,
    /// Request identity; no reservation grant or relocation until host response.
    pub reservation_request: Option<(String, i64)>,
}

#[derive(Clone, Debug)]
pub struct HouseFinderNeighborhood {
    pub guid: String,
    pub name: String,
    pub neighborhood_type: i64,
    pub owner_type: i64,
    pub suggestion_reason: i64,
    pub ui_map_id: i64,
    pub texture_suffix: String,
    pub faction_matches: bool,
    pub plots: Vec<HouseFinderPlot>,
}

#[derive(Clone, Debug)]
pub struct HouseFinderPlot {
    pub x: f64,
    pub y: f64,
    pub owner_type: i64,
    pub plot_id: Option<i64>,
    pub plot_cost: Option<f64>,
    pub owner_name: Option<String>,
}

#[derive(Clone, Debug)]
pub enum HouseFinderReply {
    Neighborhoods {
        result: Val,
        rows: Vec<HouseFinderNeighborhood>,
    },
    Plots(Vec<HouseFinderPlot>),
}

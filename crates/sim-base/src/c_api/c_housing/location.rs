#[derive(Clone, Debug, Default)]
pub struct LocationState {
    pub inside_plot: bool,
    pub on_neighborhood_map: bool,
    pub current_neighborhood_guid: Option<String>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub current_neighborhood_name: String,
}

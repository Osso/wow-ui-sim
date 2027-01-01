#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct HousingObservation {
    pub basic_exterior_hovered: bool,
    pub basic_hovered_decor_guid: Option<String>,
    pub cleanup_hovered_decor_guid: Option<String>,
    pub customize_hovered_decor_guid: Option<String>,
    pub expert_exterior_hovered: bool,
    pub expert_hovered_decor_guid: Option<String>,
    pub selected_room_guid: Option<String>,
    pub selected_stairwell_room_count: u32,
    pub preview_dye_item_count: u32,
    pub in_other_players_plot: bool,
}

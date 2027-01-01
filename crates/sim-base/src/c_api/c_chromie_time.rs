/// R88h129: ChromieTimeUIDocumentation.lua:54–66.
#[derive(Clone, Debug)]
pub struct ChromieCampaign {
    pub id: u32,
    pub name: String,
    pub description: String,
    pub map_atlas: String,
    pub preview_atlas: String,
    pub completed: bool,
    pub already_on: bool,
    pub recommended: bool,
    pub sort_priority: f64,
}
